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

//! The service: the only way to the data of this plugin. It checks permissions itself, so no caller can skip them.

mod bookmark;
mod reminder;

use kampus_access::{Actor, PrincipalId};
use kampus_common::{Error, Result};
use kampus_module::ServiceContext;

use crate::Bookmarks;

/// Adds the bookmarks to the services of the process, built from those of the core.
///
/// # Errors
///
/// `internal` (`module.service_missing`) when a service it needs is not there.
pub fn register(context: ServiceContext) -> Result<ServiceContext> {
    let bookmarks = Bookmarks::new(
        context.service()?,
        context.service()?,
        context.service()?,
        context.service()?,
    );
    Ok(context.with(bookmarks))
}

/// The person behind an actor; a visitor, or someone seeing the site as another role, keeps nothing.
fn person(actor: &Actor) -> Result<PrincipalId> {
    match actor {
        Actor::Principal(principal) => Ok(*principal),
        Actor::Visitor(_) | Actor::ViewAs(..) => {
            Err(Error::permission_denied("widget_bookmarks.person_required"))
        }
    }
}
