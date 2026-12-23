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

//! A bookmark: a link a person keeps, with when to be reminded of it.

use kampus_common::Timestamp;
use serde::{Deserialize, Serialize};

kampus_common::define_id! {
    /// Identifies a bookmark.
    pub struct BookmarkId;
}

/// A link a person keeps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Bookmark {
    /// Its identifier.
    pub id: BookmarkId,
    /// The address.
    pub url: String,
    /// What the person calls it.
    pub title: String,
    /// When to be reminded of it, if ever.
    pub remind_at: Option<Timestamp>,
    /// When it was kept.
    pub created_at: Timestamp,
}

/// What a person gives to keep a link.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
pub struct BookmarkFields {
    /// The address, of the web.
    pub url: String,
    /// What the person calls it.
    pub title: String,
    /// When to be reminded of it; never when left out.
    #[serde(default)]
    pub remind_at: Option<Timestamp>,
}
