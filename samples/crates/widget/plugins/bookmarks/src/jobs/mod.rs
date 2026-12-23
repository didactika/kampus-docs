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

//! The job of this plugin: reminding people of the bookmarks whose time came, every five minutes.

use kampus_module::{JobDeclaration, JobFuture, JobRun, ScheduleDeclaration};
use kampus_notify::Notify;

use crate::Bookmarks;

/// The jobs of this plugin.
pub const JOBS: &[JobDeclaration] = &[JobDeclaration {
    code: "widget_bookmarks.remind",
    summary: "Remind people of the bookmarks whose time came",
    max_attempts: 5,
    backoff_seconds: 60,
    timeout_seconds: 300,
    concurrency: Some("all"),
    run: remind,
}];

/// The schedules of this plugin.
pub const SCHEDULES: &[ScheduleDeclaration] = &[ScheduleDeclaration {
    job: "widget_bookmarks.remind",
    cron: "*/5 * * * *",
    time_zone: "UTC",
}];

/// Reminds people in batches until none is due.
fn remind(run: JobRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        let bookmarks = run.services.service::<Bookmarks>()?;
        let notify = run.services.service::<Notify>()?;
        while bookmarks.remind_due(&notify).await? > 0 {}
        Ok(())
    })
}
