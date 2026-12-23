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

//! Reminding people of the links whose time came.

use kampus_access::PrincipalId;
use kampus_common::Result;
use kampus_notify::Notify;
use serde_json::json;
use sqlx::Row;

use crate::settings::notifications::REMINDER;
use crate::{BookmarkId, Bookmarks, sql};

/// How many links one batch reminds of.
const BATCH: i64 = 100;

impl Bookmarks {
    /// Reminds people of the links whose time came, at most a batch; returns how many there were. Running again after
    /// a failure reminds nobody twice: each notification names its bookmark, and notify keeps one of each.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn remind_due(&self, notify: &Notify) -> Result<usize> {
        let due = sqlx::query(sql(format!(
            "select id, owner_id, title from {} where remind_at <= now() and reminded_at is null
             order by remind_at limit $1",
            self.table("bookmark")
        )))
        .bind(BATCH)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        for row in &due {
            let id = BookmarkId::from_uuid(row.get("id"));
            notify
                .notify(
                    REMINDER,
                    PrincipalId::from_uuid(row.get("owner_id")),
                    json!({ "bookmark": id, "title": row.get::<String, _>("title") }),
                    Some(&id.to_string()),
                )
                .await?;
            sqlx::query(sql(format!(
                "update {} set reminded_at = now() where id = $1",
                self.table("bookmark")
            )))
            .bind(id.as_uuid())
            .execute(self.db.pool())
            .await
            .map_err(kampus_db::classify)?;
        }
        Ok(due.len())
    }
}
