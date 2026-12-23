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

/** The window the agenda reads and what of it shows. */

import { describe, expect, it } from "vitest";

import { shownOf, windowOf, type Item } from "../src/window";

/** A date of the calendar, of an activity when it names one. */
const item = (title: string, course_module: string | null): Item =>
  ({ kind: course_module ? "due" : "entry", title, starts_at: "2030-03-01T09:00:00Z", all_day: false, course_module }) as Item;

describe("the agenda", () => {
  it("asks for the days ahead from a moment", () => {
    expect(windowOf(2, new Date("2030-03-01T00:00:00Z"))).toBe("from=2030-03-01T00%3A00%3A00.000Z&to=2030-03-03T00%3A00%3A00.000Z");
  });

  it("shows every date, or only those of activities", () => {
    const items = [item("Open day", null), item("Quiz", "0197a000-0000-7000-8000-000000000001")];
    expect(shownOf(items, "all")).toHaveLength(2);
    expect(shownOf(items, "activities").map((i) => i.title)).toEqual(["Quiz"]);
  });
});
