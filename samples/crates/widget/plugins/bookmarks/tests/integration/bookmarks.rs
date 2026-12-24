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
// @package   kampus-widget-bookmarks
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Keeping links: once each, up to the limit of the campus, seen by their owner alone, reminded of once, and erased
//! with the person.

use axum::http::{Method, StatusCode};
use kampus_common::{ErrorKind, PageRequest, Timestamp};
use kampus_notify::Notify;
use kampus_settings::Settings;
use kampus_widget_bookmarks::settings::LIMIT;
use kampus_widget_bookmarks::{BookmarkFields, Bookmarks};
use serde_json::json;

use crate::world::world;

/// A link to keep.
fn link(url: &str) -> BookmarkFields {
    BookmarkFields {
        url: url.to_owned(),
        title: "A reading".to_owned(),
        remind_at: None,
    }
}

#[tokio::test]
async fn a_link_is_kept_once_and_only_its_owner_sees_it() {
    let w = world().await;
    let bookmarks: Bookmarks = w.services.service().unwrap();
    bookmarks
        .add(&w.lea, w.campus, link("https://example.org/a"))
        .await
        .unwrap();
    let again = bookmarks
        .add(&w.lea, w.campus, link("https://example.org/a"))
        .await
        .unwrap_err();
    assert_eq!(again.kind(), ErrorKind::Conflict);
    let page = PageRequest::default();
    assert_eq!(bookmarks.list(&w.lea, &page).await.unwrap().items.len(), 1);
    assert_eq!(bookmarks.list(&w.max, &page).await.unwrap().items, Vec::new());
    w.drop().await;
}

#[tokio::test]
async fn a_person_keeps_as_many_links_as_the_campus_allows() {
    let w = world().await;
    let settings: Settings = w.services.service().unwrap();
    settings
        .set(&w.lea, LIMIT, w.campus, json!(1), false, None)
        .await
        .unwrap();
    let bookmarks: Bookmarks = w.services.service().unwrap();
    bookmarks
        .add(&w.lea, w.campus, link("https://example.org/a"))
        .await
        .unwrap();
    let full = bookmarks
        .add(&w.lea, w.campus, link("https://example.org/b"))
        .await
        .unwrap_err();
    assert_eq!(full.code(), "widget_bookmarks.limit_reached");
    w.drop().await;
}

#[tokio::test]
async fn a_reminder_arrives_once() {
    let w = world().await;
    let bookmarks: Bookmarks = w.services.service().unwrap();
    let notify: Notify = w.services.service().unwrap();
    let due = BookmarkFields {
        remind_at: Some(Timestamp::parse_rfc3339("2026-01-01T09:00:00Z").unwrap()),
        ..link("https://example.org/a")
    };
    bookmarks.add(&w.lea, w.campus, due).await.unwrap();
    assert_eq!(bookmarks.remind_due(&notify).await.unwrap(), 1);
    assert_eq!(bookmarks.remind_due(&notify).await.unwrap(), 0);
    let inbox = notify.inbox(&w.lea, false, 10, None).await.unwrap();
    assert_eq!(inbox.notifications.len(), 1);
    assert_eq!(inbox.notifications[0].type_code, "widget_bookmarks.reminder");
    w.drop().await;
}

#[tokio::test]
async fn the_routes_answer_as_a_client_sees_them() {
    let w = world().await;
    let path = "/api/v1/widget_bookmarks/bookmarks";
    let (visitor, _) = w.call(Method::GET, path, None, None).await;
    assert_eq!(visitor, StatusCode::FORBIDDEN);

    let lea = w.session("lea").await;
    let wrong = json!({ "url": "not an address", "title": "" });
    let (status, problem) = w.call(Method::POST, path, Some(&lea), Some(wrong)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(problem["code"], "widget_bookmarks.bookmark_invalid");
    assert_eq!(problem["fields"][0]["field"], "url");

    let right = json!({ "url": "https://example.org", "title": "Example" });
    let (status, kept) = w.call(Method::POST, path, Some(&lea), Some(right)).await;
    assert_eq!(status, StatusCode::CREATED, "{kept}");
    let one = format!("{path}/{}", kept["id"].as_str().unwrap());
    let max = w.session("max").await;
    let (status, _) = w.call(Method::DELETE, &one, Some(&max), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "nobody else reaches it");
    let (status, _) = w.call(Method::DELETE, &one, Some(&lea), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    w.drop().await;
}

#[tokio::test]
async fn erasing_a_person_takes_their_links() {
    let w = world().await;
    let bookmarks: Bookmarks = w.services.service().unwrap();
    bookmarks
        .add(&w.lea, w.campus, link("https://example.org/a"))
        .await
        .unwrap();
    let kampus_access::Actor::Principal(account) = w.lea else {
        panic!("a person")
    };
    let data = bookmarks.personal_data(account.as_uuid()).await.unwrap();
    assert_eq!(data["bookmark"][0]["url"], "https://example.org/a");
    let report = bookmarks.erase_personal_data(account.as_uuid()).await.unwrap();
    assert_eq!(report["deleted"]["bookmark"], 1);
    w.drop().await;
}
