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

//! The bookmarks widget: links a person keeps for later, with an optional reminder. A plugin of the widget type that
//! keeps data of its own: a table, a permission, a setting, routes, an event, a job, a type of notification and the
//! handler of the personal data it holds.

pub mod db;
pub mod events;
pub mod http;
pub mod jobs;
pub mod model;
pub mod module;
pub mod permissions;
pub mod privacy;
pub mod service;
pub mod settings;

use kampus_access::Access;
use kampus_db::Database;
use kampus_events::Events;
use kampus_settings::Settings;

pub use model::{Bookmark, BookmarkFields, BookmarkId};
pub use module::MODULE;

/// The bookmarks of an installation.
#[derive(Debug, Clone)]
pub struct Bookmarks {
    /// The database of the installation.
    db: Database,
    /// Access, for checks.
    access: Access,
    /// Settings, for how many a person may keep.
    settings: Settings,
    /// Events, to say what was kept.
    events: Events,
}

impl Bookmarks {
    /// The bookmarks of an installation.
    #[must_use]
    pub const fn new(db: Database, access: Access, settings: Settings, events: Events) -> Self {
        Self {
            db,
            access,
            settings,
            events,
        }
    }

    /// The quoted name of a table of this plugin.
    fn table(&self, name: &str) -> String {
        format!("{}.\"{name}\"", self.db.prefix().schema(module::NAME))
    }
}

/// Wraps SQL built by this plugin as audited: only quoted, prefixed table names are interpolated, and every value is
/// bound.
fn sql(text: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(text)
}
