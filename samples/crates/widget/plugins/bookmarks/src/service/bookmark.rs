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

//! Keeping, listing and removing the links of a person.

use kampus_access::{Actor, ScopeId};
use kampus_common::{Cursor, Error, FieldError, Page, PageRequest, Result, Timestamp};
use kampus_events::Publish;
use serde_json::json;
use sqlx::Row;
use sqlx::postgres::PgRow;

use super::person;
use crate::permissions::KEEP_OWN;
use crate::settings::LIMIT;
use crate::{Bookmark, BookmarkFields, BookmarkId, Bookmarks, events, sql};

/// The longest title, in characters.
const TITLE_LIMIT: usize = 200;

/// The longest address, in characters.
const URL_LIMIT: usize = 2000;

/// A bookmark from its row.
fn bookmark(row: &PgRow) -> Bookmark {
    Bookmark {
        id: BookmarkId::from_uuid(row.get("id")),
        url: row.get("url"),
        title: row.get("title"),
        remind_at: row
            .get::<Option<time::OffsetDateTime>, _>("remind_at")
            .map(Timestamp::from_offset_date_time),
        created_at: Timestamp::from_offset_date_time(row.get("created_at")),
    }
}

/// Checks what a person gives, naming every field that fails, and trims it.
fn checked(fields: &BookmarkFields) -> Result<BookmarkFields> {
    let mut problems = Vec::new();
    let url = fields.url.trim().to_owned();
    let web = url.starts_with("https://") || url.starts_with("http://");
    if !web || url.chars().any(char::is_whitespace) || url.chars().count() > URL_LIMIT {
        problems.push(FieldError::new("url", "url"));
    }
    let title = fields.title.trim().to_owned();
    if title.is_empty() || title.chars().count() > TITLE_LIMIT {
        problems.push(FieldError::new("title", "length"));
    }
    if problems.is_empty() {
        Ok(BookmarkFields {
            url,
            title,
            remind_at: fields.remind_at,
        })
    } else {
        Err(Error::validation("widget_bookmarks.bookmark_invalid", problems))
    }
}

impl Bookmarks {
    /// Keeps a link for the actor; needs `widget_bookmarks.bookmark.keep_own` in the campus.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission, `validation` (`widget_bookmarks.bookmark_invalid`) for an address
    /// or a title that does not fit, `conflict` for a link kept before and (`widget_bookmarks.limit_reached`) when the
    /// person keeps as many as the campus allows.
    pub async fn add(&self, actor: &Actor, campus: ScopeId, fields: BookmarkFields) -> Result<Bookmark> {
        let owner = person(actor)?;
        self.access.require(actor, KEEP_OWN, campus).await?;
        let fields = checked(&fields)?;
        let limit = self
            .settings
            .resolve(LIMIT, campus)
            .await?
            .value
            .as_i64()
            .unwrap_or_default();

        let mut tx = self.db.begin().await?;
        // Two requests of one person wait for each other, so neither counts without the other's link.
        sqlx::query("select pg_advisory_xact_lock(hashtextextended($1, 0))")
            .bind(format!("widget_bookmarks:{owner}"))
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
        let kept: i64 = sqlx::query_scalar(sql(format!(
            "select count(*) from {} where owner_id = $1",
            self.table("bookmark")
        )))
        .bind(owner.as_uuid())
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        if kept >= limit {
            return Err(
                Error::conflict("widget_bookmarks.limit_reached").with_param("limit", limit.to_string())
            );
        }
        let row = sqlx::query(sql(format!(
            "insert into {} (id, owner_id, url, title, remind_at) values ($1, $2, $3, $4, $5)
             returning id, url, title, remind_at, created_at",
            self.table("bookmark")
        )))
        .bind(BookmarkId::generate().as_uuid())
        .bind(owner.as_uuid())
        .bind(&fields.url)
        .bind(&fields.title)
        .bind(fields.remind_at.map(|at| at.as_offset_date_time()))
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let added = bookmark(&row);
        let mut event = Publish::new(
            events::BOOKMARK_ADDED,
            Some(added.id.as_uuid()),
            json!({ "bookmark": added.id, "account": owner }),
        );
        event.scope = Some(campus.as_uuid());
        event.actor = Some(owner.as_uuid());
        self.events.publish_in(&mut tx, event).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(added)
    }

    /// A page of the links of the actor, newest first.
    ///
    /// # Errors
    ///
    /// `permission_denied` for a visitor, `validation` for a cursor of another list.
    pub async fn list(&self, actor: &Actor, page: &PageRequest) -> Result<Page<Bookmark>> {
        let owner = person(actor)?;
        let after = page
            .after()
            .map(|cursor| uuid::Uuid::from_slice(cursor.as_bytes()))
            .transpose()
            .map_err(|_| {
                Error::validation("common.page_invalid", vec![FieldError::new("after", "cursor")])
            })?;
        // One more than the page tells whether another follows; identifiers are ordered by creation.
        let rows = sqlx::query(sql(format!(
            "select id, url, title, remind_at, created_at from {}
             where owner_id = $1 and ($2::uuid is null or id < $2) order by id desc limit $3",
            self.table("bookmark")
        )))
        .bind(owner.as_uuid())
        .bind(after)
        .bind(i64::from(page.limit()) + 1)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut items: Vec<Bookmark> = rows.iter().map(bookmark).collect();
        let limit = usize::try_from(page.limit()).unwrap_or(usize::MAX);
        let more = items.len() > limit;
        items.truncate(limit);
        let next = items
            .last()
            .filter(|_| more)
            .map(|last| Cursor::from_bytes(last.id.as_uuid().as_bytes().to_vec()));
        Ok(Page { items, next })
    }

    /// Removes a link of the actor.
    ///
    /// # Errors
    ///
    /// `not_found` (`widget_bookmarks.bookmark_not_found`) for one that does not exist or belongs to someone else.
    pub async fn remove(&self, actor: &Actor, id: BookmarkId) -> Result<()> {
        let removed = sqlx::query(sql(format!(
            "delete from {} where id = $1 and owner_id = $2",
            self.table("bookmark")
        )))
        .bind(id.as_uuid())
        .bind(person(actor)?.as_uuid())
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .rows_affected();
        if removed == 0 {
            return Err(Error::not_found("widget_bookmarks.bookmark_not_found"));
        }
        Ok(())
    }
}
