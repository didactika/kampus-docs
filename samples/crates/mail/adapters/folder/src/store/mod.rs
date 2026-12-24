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

//! The folder: each message is built as an email and written whole under a name of its own.

use std::path::PathBuf;

use async_trait::async_trait;
use kampus_common::{AdapterSettings, Error, FieldError, Result};
use kampus_mail::{Mail, Mailer};
use lettre::Message;
use lettre::message::Mailbox;
use lettre::message::header::ContentType;

/// A folder of messages and who they come from.
#[derive(Debug)]
pub struct Folder {
    /// Where the messages are written.
    path: PathBuf,
    /// Who they come from.
    from: Mailbox,
    /// The ending of their files.
    extension: String,
}

/// The error of settings that cannot open the adapter.
fn invalid(field: &str, rule: &str) -> Error {
    Error::validation("mail.settings_invalid", vec![FieldError::new(field, rule)])
}

/// The error of a folder that cannot be written now.
fn failed(error: std::io::Error) -> Error {
    Error::unavailable("mail.failed").with_source(error)
}

impl Folder {
    /// Opens the folder of the settings, without touching it yet.
    ///
    /// # Errors
    ///
    /// `validation` (`mail.settings_invalid`) for a path that is not absolute, or without a `from` that is an address,
    /// or for an `extension` that is not letters and digits.
    pub fn open(settings: &AdapterSettings) -> Result<Self> {
        let path = PathBuf::from(settings.location());
        if !path.is_absolute() {
            return Err(invalid("url", "absolute_path"));
        }
        let from = settings
            .option("from")
            .ok_or_else(|| invalid("from", "required"))?
            .parse()
            .map_err(|_| invalid("from", "email"))?;
        let extension = settings.option("extension").unwrap_or("eml").to_owned();
        if extension.is_empty() || !extension.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err(invalid("extension", "alphanumeric"));
        }
        Ok(Self {
            path,
            from,
            extension,
        })
    }

    /// The email of a message.
    fn message(&self, mail: &Mail) -> Result<Vec<u8>> {
        let refused = || Error::validation("mail.invalid", vec![FieldError::new("to", "email")]);
        let mut builder = Message::builder()
            .from(self.from.clone())
            .subject(mail.subject())
            .date_now()
            .header(ContentType::TEXT_PLAIN);
        for to in mail.to() {
            builder = builder.to(to.parse().map_err(|_| refused())?);
        }
        Ok(builder
            .body(mail.text().to_owned())
            .map_err(|_| refused())?
            .formatted())
    }
}

#[async_trait]
impl Mailer for Folder {
    async fn send(&self, mail: &Mail) -> Result<()> {
        let message = self.message(mail)?;
        // Written under another name and renamed, so whoever watches the folder never reads half a message.
        let name = uuid::Uuid::now_v7();
        let draft = self.path.join(format!("{name}.part"));
        tokio::fs::write(&draft, message).await.map_err(failed)?;
        tokio::fs::rename(&draft, self.path.join(format!("{name}.{}", self.extension)))
            .await
            .map_err(failed)
    }

    async fn check(&self) -> Result<()> {
        let folder = tokio::fs::metadata(&self.path).await.map_err(failed)?;
        if folder.is_dir() {
            Ok(())
        } else {
            Err(Error::unavailable("mail.failed").with_param("cause", "not_a_folder"))
        }
    }
}
