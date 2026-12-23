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

//! The personal data this plugin keeps, and how to export and erase it.

use kampus_common::Result;
use kampus_module::{PrivacyFuture, PrivacyHandlerDeclaration, PrivacyRun};
use serde_json::{Value, json};

use crate::{Bookmarks, sql};

/// The handlers of this plugin.
pub const HANDLERS: &[PrivacyHandlerDeclaration] = &[PrivacyHandlerDeclaration {
    code: "widget_bookmarks.bookmarks",
    purpose: "The links a person keeps for later",
    export,
    erase,
}];

/// Exports the links of the account of a request.
fn export(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Bookmarks>()?
            .personal_data(run.account)
            .await
    })
}

/// Erases the links of the account of a request.
fn erase(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Bookmarks>()?
            .erase_personal_data(run.account)
            .await
    })
}

impl Bookmarks {
    /// Everything this plugin keeps about an account, by table.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn personal_data(&self, account: uuid::Uuid) -> Result<Value> {
        let rows: Value = sqlx::query_scalar(sql(format!(
            "select coalesce(jsonb_agg(to_jsonb(b)), '[]'::jsonb) from {} b where b.owner_id = $1",
            self.table("bookmark")
        )))
        .bind(account)
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(json!({ "bookmark": rows }))
    }

    /// Deletes everything this plugin keeps about an account; returns how much.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn erase_personal_data(&self, account: uuid::Uuid) -> Result<Value> {
        let deleted = sqlx::query(sql(format!(
            "delete from {} where owner_id = $1",
            self.table("bookmark")
        )))
        .bind(account)
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .rows_affected();
        Ok(json!({ "deleted": { "bookmark": deleted } }))
    }
}
