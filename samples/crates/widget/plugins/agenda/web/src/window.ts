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
// @package   kampus-widget-agenda
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** The window of time the agenda reads, and what of it a person asked to see. */

import type { Schema } from "@kampus/sdk";

/** One thing of the agenda, as the calendar of the core answers it. */
export type Item = Schema<"Item">;

/** What the agenda shows: everything, or only what the courses ask for. */
export type Shown = "all" | "activities";

/** The query of the calendar for some days from a moment. */
export function windowOf(days: number, now: Date): string {
  const to = new Date(now.getTime() + days * 24 * 60 * 60 * 1000);
  return new URLSearchParams({ from: now.toISOString(), to: to.toISOString() }).toString();
}

/** The things to show, in the order they were given: all of them, or only the dates of activities. */
export function shownOf(items: readonly Item[], shown: Shown): readonly Item[] {
  return shown === "all" ? items : items.filter((item) => item.course_module);
}
