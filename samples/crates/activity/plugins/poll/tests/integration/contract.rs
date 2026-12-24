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

//! What every activity keeps, checked by the kit of Kampus: who reads a poll, its conditions, seeing it as a learner,
//! privacy, its copy, starting it again and taking it to another course.

use serde_json::json;

use crate::support::kit::{Subject, keeps_the_contract};

#[tokio::test]
async fn a_poll_keeps_what_every_activity_promises() {
    keeps_the_contract(&Subject {
        code: "activity_poll",
        settings: || json!({ "question": "Where to?", "options": "The coast\nThe museum" }),
        prepare: None,
        read: Some("/activity_poll/polls/{module}"),
        take_part: Some(|site, module, session| {
            Box::pin(async move {
                let path = format!("/activity_poll/polls/{module}/vote");
                site.put(session, &path, json!({ "choice": "The coast" })).await
            })
        }),
    })
    .await;
}
