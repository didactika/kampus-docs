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
// @package   @kampus/activity-poll
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** What a poll shows inside the page the campus gives it: read on the server, and voted in the browser. */

import type { Schema } from "@kampus/sdk";
import { type ActivityProps, EmptyState, requestI18n, serverApi } from "@kampus/web/host";

import { PollCard } from "./PollCard";

/** Reads the poll as the person sees it; one without its question yet says so. */
export async function PollView({ module }: ActivityProps) {
  const [{ t }, poll] = await Promise.all([requestI18n(), serverApi<Schema<"ActivityPollPoll">>(`/activity_poll/polls/${module.id}`)]);
  if (!poll.question || poll.choices.length === 0) return <EmptyState icon="activity_poll.ballot" message={t("activity_poll.empty")} />;
  return <PollCard module={module.id} poll={poll} />;
}
