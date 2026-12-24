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

//! The votes at each moment of the life of their poll. Everything runs on the connection of the change, so it happens
//! with it or not at all; the question and the options are settings, which Kampus copies and takes out itself.

use kampus_common::{Error, Result};
use kampus_module::{ActivityFuture, Identities, ModuleExport, ModuleImport, ModuleReset};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use super::sql;
use crate::Polls;

/// A vote as it goes from one course to another.
#[derive(Debug, Serialize, Deserialize)]
struct ExportedVote {
    /// Who voted.
    account: Uuid,
    /// The words of the option.
    choice: String,
}

/// Takes the votes of a poll away: it starts again.
pub(crate) fn reset(
    ModuleReset {
        module,
        conn,
        services,
        ..
    }: ModuleReset<'_>,
) -> ActivityFuture<'_, ()> {
    Box::pin(async move {
        let polls = services.service::<Polls>()?;
        sqlx::query(sql(format!(
            "delete from {} where course_module_id = $1",
            polls.table("vote")
        )))
        .bind(module)
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    })
}

/// Takes the votes out, only when what people did goes too.
pub(crate) fn export(
    ModuleExport {
        module,
        people,
        conn,
        services,
        ..
    }: ModuleExport<'_>,
) -> ActivityFuture<'_, Value> {
    Box::pin(async move {
        let votes = if people {
            services.service::<Polls>()?.votes_in(conn, module).await?
        } else {
            Vec::new()
        };
        Ok(json!({ "votes": votes }))
    })
}

/// Brings in the votes of the people who came too.
pub(crate) fn import(
    ModuleImport {
        into,
        data,
        identities,
        ..
    }: ModuleImport<'_>,
) -> ActivityFuture<'_, ()> {
    Box::pin(async move {
        let votes: Vec<ExportedVote> = serde_json::from_value(data["votes"].clone())
            .map_err(|_| Error::validation("activities.export_unreadable", Vec::new()))?;
        let (accounts, choices): (Vec<Uuid>, Vec<String>) = votes
            .into_iter()
            .filter_map(|vote| Some((identities.get(Identities::ACCOUNT, vote.account)?, vote.choice)))
            .unzip();
        sqlx::query(sql(format!(
            "insert into {} (course_module_id, account_id, choice)
             select $1, account, choice from unnest($2::uuid[], $3::varchar[]) as v(account, choice)",
            into.services.service::<Polls>()?.table("vote")
        )))
        .bind(into.module)
        .bind(accounts)
        .bind(choices)
        .execute(into.conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    })
}

impl Polls {
    /// The votes of a poll, in the order of who voted.
    async fn votes_in(&self, conn: &mut PgConnection, module: Uuid) -> Result<Vec<ExportedVote>> {
        let rows: Vec<(Uuid, String)> = sqlx::query_as(sql(format!(
            "select account_id, choice from {} where course_module_id = $1 order by account_id",
            self.table("vote")
        )))
        .bind(module)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .into_iter()
            .map(|(account, choice)| ExportedVote { account, choice })
            .collect())
    }
}
