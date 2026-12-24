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

//! The mail conformance suite against a folder, whose files are what was received.

use std::path::PathBuf;
use std::sync::Arc;

use async_trait::async_trait;
use kampus_common::AdapterSettings;
use kampus_mail::conformance::{self, Inbox, Received};
use kampus_mail::{Mail, Mailer};

/// The folder of a test.
struct Written(PathBuf);

#[async_trait]
impl Inbox for Written {
    async fn received(&self) -> Vec<Received> {
        // The names are ordered by the moment they were written.
        let mut files: Vec<PathBuf> = std::fs::read_dir(&self.0)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        files.sort();
        files
            .iter()
            .map(|file| {
                let data = std::fs::read_to_string(file).unwrap();
                let to = data.lines().find_map(|line| line.strip_prefix("To: ")).unwrap();
                Received {
                    to: to.split(", ").map(str::to_owned).collect(),
                    data: data.clone(),
                }
            })
            .collect()
    }
}

/// Opens the adapter as the server does, from its URL.
async fn open(url: String, from: Option<&str>) -> kampus_common::Result<Arc<dyn Mailer>> {
    with(url, from.map(|from| ("from", from)).as_slice()).await
}

/// Opens the adapter with some options.
async fn with(url: String, options: &[(&str, &str)]) -> kampus_common::Result<Arc<dyn Mailer>> {
    let settings = AdapterSettings {
        url,
        options: options
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect(),
        ..AdapterSettings::default()
    };
    kampus_mail::open(&[kampus_mail_folder::ADAPTER], settings).await
}

#[tokio::test]
async fn a_folder_conforms() {
    let folder = tempfile::tempdir().unwrap();
    let url = format!("folder://{}", folder.path().display());
    let mailer = open(url, Some("Kampus <no-reply@example.org>")).await.unwrap();
    conformance::run(mailer.as_ref(), &Written(folder.path().to_owned())).await;
}

#[tokio::test]
async fn settings_are_checked_and_a_missing_folder_is_unavailable() {
    let from = Some("no-reply@example.org");
    let relative = open("folder://spool".to_owned(), from).await.unwrap_err();
    assert_eq!(relative.code(), "mail.settings_invalid");
    let without_sender = open("folder:///tmp".to_owned(), None).await.unwrap_err();
    assert_eq!(without_sender.code(), "mail.settings_invalid");
    let missing = open("folder:///nowhere/at/all".to_owned(), from).await.unwrap();
    assert_eq!(missing.check().await.unwrap_err().code(), "mail.failed");
}

#[tokio::test]
async fn the_files_have_the_ending_that_is_asked_for() {
    let folder = tempfile::tempdir().unwrap();
    let url = format!("folder://{}", folder.path().display());
    let from = ("from", "no-reply@example.org");
    let mailer = with(url.clone(), &[from, ("extension", "txt")]).await.unwrap();
    let mail = Mail::new(vec!["lea@example.org".to_owned()], "Hello", "A message.").unwrap();
    mailer.send(&mail).await.unwrap();
    let written = std::fs::read_dir(folder.path()).unwrap().next().unwrap().unwrap();
    assert!(written.file_name().to_string_lossy().ends_with(".txt"));
    let odd = with(url, &[from, ("extension", "../eml")]).await.unwrap_err();
    assert_eq!(odd.code(), "mail.settings_invalid");
}
