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

//! The upgrade steps of the schema of this plugin.

use kampus_db::Step;
use kampus_db::schema::{Change, Column, ColumnDefault, ForeignKey, Index, OnDelete, Table, Type};

/// The upgrade steps of this plugin. A vote keeps the words of its option, so putting the options in another order
/// changes nobody's vote.
pub const STEPS: &[Step] = &[Step {
    sequence: 1,
    name: "votes",
    revert: &[],
    action: None,
    changes: &[Change::CreateTable(Table {
        name: "vote",
        columns: &[
            Column::new("id", Type::Uuid),
            Column::new("course_module_id", Type::Uuid),
            Column::new("account_id", Type::Uuid),
            Column::new("choice", Type::Varchar(200)),
            Column::new("voted_at", Type::Timestamptz).default(ColumnDefault::Now),
        ],
        primary_key: &["id"],
        unique: &[&["course_module_id", "account_id"]],
        foreign_keys: &[
            ForeignKey {
                columns: &["course_module_id"],
                module: Some("activities"),
                table: "course_module",
                references: &["id"],
                on_delete: OnDelete::Cascade,
            },
            ForeignKey {
                columns: &["account_id"],
                module: Some("identity"),
                table: "account",
                references: &["id"],
                on_delete: OnDelete::Cascade,
            },
        ],
        indexes: &[Index {
            columns: &["account_id"],
            unique: false,
        }],
        ..Table::EMPTY
    })],
}];
