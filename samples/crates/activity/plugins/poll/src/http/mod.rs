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

//! The routes of this plugin, served under its name: `/api/v1/activity_poll/…`.

use axum::extract::{Path, State};
use axum::routing::{get, put};
use axum::{Extension, Json, Router};
use kampus_common::{Error, Result};
use kampus_identity::Identity;
use kampus_identity::http::Caller;
use kampus_module::http::{ApiResult, Body, id};
use kampus_module::{Operation, ServiceContext};

use crate::model::Vote;
use crate::permissions::VOTE;
use crate::{Poll, Polls};

/// The operations of the routes, one list per file of routes.
pub const OPERATIONS: &[&[Operation]] = &[&[
    Operation::get(
        "/polls/{id}",
        "A poll as the caller sees it, by its course module",
    )
    .returns::<Poll>(),
    Operation::put(
        "/polls/{id}/vote",
        "Vote an option of a poll, in place of the one voted before",
    )
    .body::<Vote>()
    .returns::<Poll>(),
]];

/// What the handlers share: the services, found once when the routes are built.
#[derive(Debug, Clone)]
struct Shared {
    /// The service of this plugin.
    polls: Option<Polls>,
    /// Identity, for the permissions API tokens carry.
    identity: Option<Identity>,
    /// Every service, for the conditions of an activity.
    context: ServiceContext,
}

impl Shared {
    /// The service of this plugin.
    fn polls(&self) -> Result<&Polls> {
        self.polls
            .as_ref()
            .ok_or_else(|| Error::internal("activity_poll.service_missing"))
    }

    /// The accounts, which know what an API token carries.
    fn identity(&self) -> Result<&Identity> {
        self.identity
            .as_ref()
            .ok_or_else(|| Error::internal("activity_poll.service_missing"))
    }
}

/// The routes of this plugin.
pub fn routes(context: &ServiceContext) -> Router {
    let shared = Shared {
        polls: context.service::<Polls>().ok(),
        identity: context.service::<Identity>().ok(),
        context: context.clone(),
    };
    Router::new()
        .route("/polls/{id}", get(read))
        .route("/polls/{id}/vote", put(vote))
        .with_state(shared)
}

/// A poll as the caller sees it.
async fn read(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<Json<Poll>> {
    let actor = caller.acting(shared.identity()?, VOTE, caller.campus).await?;
    let poll = shared.polls()?.poll(actor, id(&module)?, &shared.context).await?;
    Ok(Json(poll))
}

/// The vote of the caller.
async fn vote(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Body(vote): Body<Vote>,
) -> ApiResult<Json<Poll>> {
    let actor = caller.acting(shared.identity()?, VOTE, caller.campus).await?;
    let poll = shared
        .polls()?
        .vote(actor, id(&module)?, &vote.choice, &shared.context)
        .await?;
    Ok(Json(poll))
}
