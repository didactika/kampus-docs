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
// @package   kampus-widget-motto
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What the plugin offers to layouts: its one widget.

use kampus_widget::{Cells, Resize, ValueKind, WidgetDeclaration, WidgetSetting, WidgetSize};

/// The home, which customise declares.
const DASHBOARD: &str = "customise.dashboard";

/// The page of a course, which courses declares.
const COURSE_PAGE: &str = "courses.course";

/// The sizes of the widget on a kind of page: the same on every one.
const fn sizes(page_kind: &'static str) -> WidgetSize {
    WidgetSize {
        page_kind,
        min: Cells::new(3, 2),
        default: Cells::new(6, 2),
        max: Cells::new(12, 4),
        resize: Resize::Both,
        bands: &[],
        grows: false,
    }
}

/// The widget of this plugin.
pub const WIDGETS: &[WidgetDeclaration] = &[WidgetDeclaration {
    code: crate::module::NAME,
    summary: "A motto in large type, with a heading",
    icon: "format_quote",
    single: false,
    required: false,
    sizes: &[sizes(DASHBOARD), sizes(COURSE_PAGE)],
    settings: &[
        WidgetSetting {
            key: "heading",
            kind: ValueKind::Text { max: 60, default: "" },
            required: false,
            translatable: true,
        },
        WidgetSetting {
            key: "text",
            kind: ValueKind::Text {
                max: 160,
                default: "",
            },
            required: true,
            translatable: true,
        },
    ],
}];
