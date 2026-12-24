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
// @package   kampus-mail-folder
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The mail adapter for a folder: `folder:///var/spool/kampus` writes each message there as a file ending in `.eml`,
//! for another program to send or a developer to read. The sender comes from the `from` option, and `extension` gives
//! the files another ending.

mod store;

use std::sync::Arc;

use kampus_common::adapter::{AdapterOption, OptionKind};
use kampus_mail::Mailer;

pub use store::Folder;

/// The registration of this adapter.
pub const ADAPTER: kampus_mail::Adapter =
    kampus_mail::Adapter::new(kampus_common::manifest!(), &["folder"], |settings| {
        Box::pin(async move { Ok(Arc::new(Folder::open(&settings)?) as Arc<dyn Mailer>) })
    })
    .with_options(OPTIONS);

/// The options of this adapter, besides its address: `mail.from` and `mail.extension` in the configuration file,
/// `KAMPUS_MAIL_FROM` and `KAMPUS_MAIL_EXTENSION` in the environment.
const OPTIONS: &[AdapterOption] = &[
    AdapterOption::new(
        "from",
        OptionKind::Text,
        "The sender of every message: Kampus <no-reply@example.org>",
    )
    .required(),
    AdapterOption::new(
        "extension",
        OptionKind::Text,
        "The ending of the files, eml unless it is said",
    ),
];
