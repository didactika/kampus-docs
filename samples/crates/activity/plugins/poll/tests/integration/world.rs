// ------------------------------------------------------------------------------
//
//     _  __    _    __  __ ____  _   _ ____
//    | |/ /   / \  |  \/  |  _ \| | | / ___|
//    | ' /   / _ \ | |\/| | |_) | | | \___ \
//    | . \  / ___ \| |  | |  __/| |_| |___) |
//    |_|\_\/_/   \_\_|  |_|_|    \___/|____/
//
//    Knowledge Academic Modular Platform for Universal Study
//
// ------------------------------------------------------------------------------
//
// This file is part of Kampus - https://github.com/didactika/kampus
//
// Kampus is free software: you can redistribute it and/or modify it under the terms of the
// GNU Affero General Public License as published by the Free Software Foundation, either
// version 3 of the License, or (at your option) any later version.
//
// Kampus is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without
// even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License along with Kampus.
// If not, see <https://www.gnu.org/licenses/>.
//
// @package   kampus-activity-poll
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! A site of its own for each test: a fresh installation under its own prefix, the services and the routes of the
//! server, and two people of its campus.

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use http_body_util::BodyExt;
use kampus_access::{Actor, RoleId, ScopeId, ScopeKind};
use kampus_db::{Database, Prefix, Upgrader};
use kampus_identity::{MemoryCourier, Notice, PasswordCost, SecretKey};
use kampus_server::config::Tenancy;
use kampus_server::http::campus::Campuses;
use kampus_server::http::{Api, AppState, router};
use kampus_server::wiring::modules::{SCHEMAS, sync_declarations};
use kampus_server::wiring::ports::Ports;
use kampus_server::wiring::registry::MODULES;
use kampus_server::wiring::services::{Parts, Services};
use serde_json::{Value, json};
use tower::ServiceExt;

/// The password of the people of these tests.
const PASSWORD: &str = "a-long-sentence-nobody-guesses";

/// A site with two people.
pub(crate) struct World {
    /// Its routes, as a client reaches them.
    router: Router,
    /// Its database.
    pub(crate) db: Database,
    /// Its campus.
    pub(crate) campus: ScopeId,
    /// The role of whoever learns.
    pub(crate) learner: RoleId,
    /// A person of the campus.
    pub(crate) max: Actor,
    /// Keeps the files of the site while the test runs.
    _files: tempfile::TempDir,
}

/// Installs the site.
pub(crate) async fn world() -> World {
    let url = std::env::var("KAMPUS_TEST_DATABASE_URL").expect("KAMPUS_TEST_DATABASE_URL is set");
    let simple = uuid::Uuid::now_v7().simple().to_string();
    let prefix: Prefix = format!("q{}_", &simple[simple.len() - 6..]).parse().unwrap();
    let db = Database::connect(&url, prefix, 4).await.unwrap();
    Upgrader::new(&db, &SCHEMAS, kampus_common::PLATFORM_VERSION)
        .apply(true)
        .await
        .unwrap();
    sync_declarations(&db).await.unwrap();
    let files = tempfile::tempdir().unwrap();
    let ports = Ports::for_tests(files.path().to_str().unwrap()).await.unwrap();
    let courier = Arc::new(MemoryCourier::default());
    let services = Services::build(Parts {
        password_cost: Some(PasswordCost {
            memory_kib: 64,
            iterations: 1,
            parallelism: 1,
        }),
        ..Parts::new(
            db.clone(),
            &ports,
            "http://kampus.test".to_owned(),
            SecretKey::generate().unwrap(),
            courier.clone(),
        )
    })
    .unwrap();
    let platform = services.access.create_platform().await.unwrap();
    let campus = services
        .access
        .create_scope(platform, ScopeKind::Campus)
        .await
        .unwrap();
    let roles = services.access.install_campus_roles(campus).await.unwrap();
    let identity = &services.identity;
    let lea = identity
        .install_administrator(campus, "lea@example.org", "lea", PASSWORD)
        .await
        .map(Actor::Principal)
        .unwrap();
    identity
        .invite(&lea, campus, "max@example.org", Some("max"))
        .await
        .unwrap();
    let Some(Notice::Invitation { token }) = courier.last_to("max@example.org").map(|m| m.notice) else {
        panic!("an invitation is sent")
    };
    let max = identity
        .accept_invitation(&token, PASSWORD)
        .await
        .map(Actor::Principal)
        .unwrap();
    let campuses = Campuses::new(Tenancy::Single, services.access.clone());
    let state = AppState {
        db: db.clone(),
        modules: SCHEMAS.as_slice(),
        ports,
        trusted_proxies: Arc::default(),
    };
    World {
        router: router(state, Some(&Api { services, campuses })),
        db,
        campus,
        learner: roles["learner"],
        max,
        _files: files,
    }
}

impl World {
    /// Signs a person in and returns their session cookie.
    pub(crate) async fn session(&self, name: &str) -> String {
        let request = Request::post("/api/v1/identity/auth/sign-in")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({ "name": name, "password": PASSWORD }).to_string(),
            ))
            .unwrap();
        let response = self.router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
        cookie.split(';').next().unwrap().to_owned()
    }

    /// Sends a request with a session, as the web client does; returns the status and the JSON answered.
    pub(crate) async fn call(
        &self,
        method: Method,
        path: &str,
        session: Option<&str>,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        self.send(Request::builder().method(method).uri(path), session, body)
            .await
    }

    /// Publishes a course, which until then only who changes it enters.
    pub(crate) async fn publish(&self, admin: &str, course: &str) {
        let path = format!("/api/v1/courses/courses/{course}");
        let (_, read) = self.call(Method::GET, &path, Some(admin), None).await;
        let request = Request::put(format!("{path}/state"))
            .header(header::IF_MATCH, format!("\"{}\"", read["version"]));
        let (status, published) = self
            .send(request, Some(admin), Some(json!({ "to": "published" })))
            .await;
        assert_eq!(status, StatusCode::OK, "{published}");
    }

    /// Sends a request already addressed.
    async fn send(
        &self,
        mut request: axum::http::request::Builder,
        session: Option<&str>,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        if let Some(cookie) = session {
            request = request.header(header::COOKIE, cookie).header("x-kampus", "1");
        }
        let request = request
            .header(header::CONTENT_TYPE, "application/json")
            .body(body.map_or_else(Body::empty, |b| Body::from(b.to_string())))
            .unwrap();
        let response = self.router.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
    }

    /// Removes the installation.
    pub(crate) async fn drop(self) {
        for name in MODULES.iter().map(|m| m.name).chain(["db"]) {
            let schema = self.db.prefix().schema(name);
            sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
                "drop schema if exists {schema} cascade"
            )))
            .execute(self.db.pool())
            .await
            .unwrap();
        }
        self.db.close().await;
    }
}
