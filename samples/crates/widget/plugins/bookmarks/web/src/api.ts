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

/** The routes of the plugin as its client component calls them, from the browser. */

import type { Schema } from "@kampus/sdk";

/** A link the person keeps. */
export type Bookmark = Schema<"Bookmark">;

/** A page of links. */
export interface BookmarkPage {
  readonly items: readonly Bookmark[];
  /** Where the next page starts; nothing on the last one. */
  readonly next: string | null;
}

/** Where the routes of the plugin are. */
const ROOT = "/api/v1/widget_bookmarks/bookmarks";

/** What the API refused: the code of the problem and the fields that fail. */
export class Refused extends Error {
  constructor(
    readonly code: string,
    readonly fields: readonly string[],
  ) {
    super(code);
  }
}

/** Sends a change with the session of the person; `X-Kampus` tells the API it comes from its own client. */
async function send(path: string, method: "POST" | "DELETE", body?: unknown): Promise<Response> {
  const response = await fetch(`${ROOT}${path}`, {
    method,
    credentials: "same-origin",
    headers: { Accept: "application/json", "Content-Type": "application/json", "X-Kampus": "1" },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  if (!response.ok) {
    const problem = (await response.json()) as Schema<"Problem">;
    throw new Refused(problem.code, problem.fields.map((f) => f.field));
  }
  return response;
}

/** Keeps a link. */
export async function keep(url: string, title: string): Promise<Bookmark> {
  return (await send("", "POST", { url, title })).json() as Promise<Bookmark>;
}

/** Removes a link. */
export async function remove(id: string): Promise<void> {
  await send(`/${id}`, "DELETE");
}
