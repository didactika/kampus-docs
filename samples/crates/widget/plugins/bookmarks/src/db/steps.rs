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

//! The upgrade steps of the schema of this plugin.

use kampus_db::Step;
use kampus_db::schema::{Change, Column, ColumnDefault, ForeignKey, Index, OnDelete, Table, Type};

/// The upgrade steps of this plugin.
pub const STEPS: &[Step] = &[Step {
    sequence: 1,
    name: "bookmarks",
    revert: &[],
    action: None,
    changes: &[Change::CreateTable(Table {
        name: "bookmark",
        columns: &[
            Column::new("id", Type::Uuid),
            Column::new("owner_id", Type::Uuid),
            Column::new("url", Type::Text),
            Column::new("title", Type::Varchar(200)),
            Column::new("remind_at", Type::Timestamptz).nullable(),
            Column::new("reminded_at", Type::Timestamptz).nullable(),
            Column::new("created_at", Type::Timestamptz).default(ColumnDefault::Now),
        ],
        primary_key: &["id"],
        unique: &[&["owner_id", "url"]],
        foreign_keys: &[ForeignKey {
            columns: &["owner_id"],
            module: Some("identity"),
            table: "account",
            references: &["id"],
            on_delete: OnDelete::Cascade,
        }],
        indexes: &[Index {
            columns: &["remind_at"],
            unique: false,
        }],
        ..Table::EMPTY
    })],
}];
