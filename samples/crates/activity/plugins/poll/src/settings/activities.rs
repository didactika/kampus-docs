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

//! The type of activity this plugin offers, with the settings each poll keeps: the editor of a course builds their
//! fields from here. The options are one per line. `EMPTY` gives what a poll does not name, such as grades.

use kampus_activity::{
    ActivityKind, ActivitySetting, ActivityTypeDeclaration, CourseModuleHooks, PeopleHooks, ValueKind,
    feature,
};

use crate::service::life::KEPT;

/// The type of this plugin.
pub const ACTIVITY_TYPES: &[ActivityTypeDeclaration] = &[ActivityTypeDeclaration {
    code: crate::module::NAME,
    kind: ActivityKind::Activity,
    summary: "A question with options, each person votes once",
    icon: "activity_poll.ballot",
    features: &[feature::COPY, feature::SUBMISSIONS],
    settings: &[
        ActivitySetting {
            key: "question",
            kind: ValueKind::Text {
                max: 200,
                default: "",
            },
        },
        ActivitySetting {
            key: "options",
            kind: ValueKind::Text {
                max: 5000,
                default: "",
            },
        },
    ],
    hooks: CourseModuleHooks {
        reset: Some(|reset| KEPT.reset(reset)),
        export: Some(|export| KEPT.export(export)),
        import: Some(|import| KEPT.import(import)),
        people: Some(PeopleHooks {
            export: |export| KEPT.export_people(export),
            import: |import| KEPT.import_people(import),
        }),
        ..CourseModuleHooks::NONE
    },
    ..ActivityTypeDeclaration::EMPTY
}];
