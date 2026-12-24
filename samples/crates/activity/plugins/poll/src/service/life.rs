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

//! What goes with a poll in tables of its own: the votes. The question and the options are settings, which Kampus
//! copies and takes out itself.

use kampus_activity::Identities;
use kampus_activity::rows::{Holds, KeptColumn, KeptRows, KeptTable};

/// The votes, which are what people did: they stay out of a copy, go away when the poll starts again, and go to another
/// campus only with the people.
pub(crate) const KEPT: KeptRows = KeptRows {
    plugin: crate::module::NAME,
    tables: &[KeptTable {
        name: "vote",
        by: "course_module_id",
        people: true,
        columns: &[
            KeptColumn::of("course_module_id", Holds::Known(Identities::MODULE)),
            KeptColumn::of("account_id", Holds::Known(Identities::ACCOUNT)),
            KeptColumn::value("choice"),
            KeptColumn::value("voted_at"),
        ],
    }],
    instance: None,
};
