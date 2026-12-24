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

//! The routes of this plugin, served under its name: `/api/v1/widget_bookmarks/…`.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{delete, get};
use axum::{Extension, Json, Router};
use kampus_common::{Error, Page, PageRequest, Result};
use kampus_identity::Identity;
use kampus_identity::http::Caller;
use kampus_module::http::{ApiResult, Body, id};
use kampus_module::{Operation, ServiceContext};
use serde::Deserialize;

use crate::permissions::KEEP_OWN;
use crate::{Bookmark, BookmarkFields, Bookmarks};

/// The operations of the routes, one list per file of routes.
pub const OPERATIONS: &[&[Operation]] = &[&[
    Operation::get(
        "/bookmarks",
        "A page of the bookmarks of the caller, newest first (query `limit`, `after`)",
    )
    .returns::<Page<Bookmark>>(),
    Operation::post("/bookmarks", "Keep a link")
        .body::<BookmarkFields>()
        .creates::<Bookmark>(),
    Operation::delete("/bookmarks/{id}", "Remove a bookmark of the caller").no_content(),
]];

/// What the handlers share: the services, found once when the routes are built.
#[derive(Debug, Clone)]
struct Shared {
    /// The service of this plugin.
    bookmarks: Option<Bookmarks>,
    /// Identity, for the permissions API tokens carry.
    identity: Option<Identity>,
}

impl Shared {
    /// The service of this plugin.
    fn bookmarks(&self) -> Result<&Bookmarks> {
        self.bookmarks
            .as_ref()
            .ok_or_else(|| Error::internal("widget_bookmarks.service_missing"))
    }

    /// Identity.
    fn identity(&self) -> Result<&Identity> {
        self.identity
            .as_ref()
            .ok_or_else(|| Error::internal("widget_bookmarks.service_missing"))
    }
}

/// The routes of this plugin.
pub fn routes(context: &ServiceContext) -> Router {
    let shared = Shared {
        bookmarks: context.service::<Bookmarks>().ok(),
        identity: context.service::<Identity>().ok(),
    };
    Router::new()
        .route("/bookmarks", get(list).post(add))
        .route("/bookmarks/{id}", delete(remove))
        .with_state(shared)
}

/// A page of a list.
#[derive(Debug, Deserialize)]
struct Listing {
    /// How many items.
    limit: Option<u32>,
    /// Where the page starts.
    after: Option<String>,
}

/// The bookmarks of the caller.
async fn list(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Query(listing): Query<Listing>,
) -> ApiResult<Json<Page<Bookmark>>> {
    let page = PageRequest::new(listing.limit, listing.after.as_deref())?;
    let actor = caller.acting(shared.identity()?, KEEP_OWN, caller.campus).await?;
    Ok(Json(shared.bookmarks()?.list(actor, &page).await?))
}

/// Keeps a link for the caller.
async fn add(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Body(fields): Body<BookmarkFields>,
) -> ApiResult<(StatusCode, Json<Bookmark>)> {
    let actor = caller.acting(shared.identity()?, KEEP_OWN, caller.campus).await?;
    let added = shared.bookmarks()?.add(actor, caller.campus, fields).await?;
    Ok((StatusCode::CREATED, Json(added)))
}

/// Removes a bookmark of the caller.
async fn remove(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(bookmark): Path<String>,
) -> ApiResult<StatusCode> {
    let actor = caller.acting(shared.identity()?, KEEP_OWN, caller.campus).await?;
    shared.bookmarks()?.remove(actor, id(&bookmark)?).await?;
    Ok(StatusCode::NO_CONTENT)
}
