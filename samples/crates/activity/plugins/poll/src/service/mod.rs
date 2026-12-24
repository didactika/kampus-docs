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

//! The service: the only way to the votes. It asks activities for the poll as the person sees it, so what hides or
//! closes an activity holds here too, and progress is told of each vote.

use std::collections::BTreeMap;

use kampus_access::{Access, Actor, PrincipalId};
use kampus_activities::{Activities, Module, ModuleId};
use kampus_common::{Error, FieldError, Result};
use kampus_db::Database;
use kampus_module::ServiceContext;
use kampus_progress::Progress;
use sqlx::Row;

use crate::module::NAME;
use crate::permissions::{VIEW_RESULT, VOTE};
use crate::{Choice, Poll};

/// The longest option, in characters.
const LONGEST: usize = 200;

/// The polls of an installation.
#[derive(Debug, Clone)]
pub struct Polls {
    /// The database of the installation.
    db: Database,
    /// Access, for checks.
    access: Access,
    /// Activities, which has the polls and what they ask.
    activities: Activities,
    /// Progress, which a vote may complete.
    progress: Progress,
}

/// Adds the polls to the services of the process, built from those of the core.
///
/// # Errors
///
/// `internal` (`module.service_missing`) when a service it needs is not there.
pub fn register(context: ServiceContext) -> Result<ServiceContext> {
    let polls = Polls {
        db: context.service()?,
        access: context.service()?,
        activities: context.service()?,
        progress: context.service()?,
    };
    Ok(context.with(polls))
}

/// Wraps SQL built by this plugin as audited: only quoted, prefixed table names are interpolated, and every value is
/// bound.
pub(crate) fn sql(text: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(text)
}

/// The person behind an actor; a visitor, or someone seeing the site as another role, does not vote.
const fn person(actor: &Actor) -> Option<PrincipalId> {
    match actor {
        Actor::Principal(principal) => Some(*principal),
        Actor::Visitor(_) | Actor::ViewAs(..) => None,
    }
}

/// A setting of a poll, as text.
fn setting<'m>(module: &'m Module, key: &str) -> &'m str {
    module
        .settings
        .get(key)
        .and_then(|v| v.as_str())
        .unwrap_or_default()
}

/// The options of a poll: a line each, without repeating any.
fn options(module: &Module) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for line in setting(module, "options").lines().map(str::trim) {
        let text: String = line.chars().take(LONGEST).collect();
        if !text.is_empty() && !found.contains(&text) {
            found.push(text);
        }
    }
    found
}

impl Polls {
    /// The database of the installation.
    pub(crate) const fn db(&self) -> &Database {
        &self.db
    }

    /// The quoted name of a table of this plugin.
    pub(crate) fn table(&self, name: &str) -> String {
        format!("{}.\"{name}\"", self.db.prefix().schema(NAME))
    }

    /// A poll the actor may open.
    async fn open(&self, actor: &Actor, id: ModuleId, services: &ServiceContext) -> Result<Module> {
        let module = self.activities.available_module(actor, id, services).await?;
        if module.type_code != NAME {
            return Err(Error::not_found("activity_poll.poll_not_found"));
        }
        if !module.available {
            return Err(Error::permission_denied("activity_poll.not_available"));
        }
        Ok(module)
    }

    /// A poll as the actor sees it.
    ///
    /// # Errors
    ///
    /// `not_found` when they do not see it, `permission_denied` when they may not open it yet.
    pub async fn poll(&self, actor: &Actor, id: ModuleId, services: &ServiceContext) -> Result<Poll> {
        let module = self.open(actor, id, services).await?;
        let mine: Option<String> = match person(actor) {
            Some(account) => sqlx::query_scalar(sql(format!(
                "select choice from {} where course_module_id = $1 and account_id = $2",
                self.table("vote")
            )))
            .bind(id.as_uuid())
            .bind(account.as_uuid())
            .fetch_optional(self.db.pool())
            .await
            .map_err(kampus_db::classify)?,
            None => None,
        };
        let told = mine.is_some() || self.access.check(actor, VIEW_RESULT, module.scope).await?.allowed;
        let counts = if told {
            self.counts(id).await?
        } else {
            BTreeMap::new()
        };
        Ok(Poll {
            question: setting(&module, "question").to_owned(),
            choices: options(&module)
                .into_iter()
                .map(|text| Choice {
                    count: told.then(|| counts.get(&text).copied().unwrap_or_default()),
                    text,
                })
                .collect(),
            mine,
            votes: person(actor).is_some() && self.access.check(actor, VOTE, module.scope).await?.allowed,
        })
    }

    /// How many voted each option.
    async fn counts(&self, id: ModuleId) -> Result<BTreeMap<String, i64>> {
        let rows = sqlx::query(sql(format!(
            "select choice, count(*) as votes from {} where course_module_id = $1 group by choice",
            self.table("vote")
        )))
        .bind(id.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows.iter().map(|r| (r.get("choice"), r.get("votes"))).collect())
    }

    /// Keeps the vote of the actor, in place of the one they had; needs `activity_poll.vote` in the poll.
    ///
    /// # Errors
    ///
    /// As [`Polls::poll`], `permission_denied` without the permission, and `validation`
    /// (`activity_poll.choice_unknown`) for an option the poll does not have.
    pub async fn vote(
        &self,
        actor: &Actor,
        id: ModuleId,
        choice: &str,
        services: &ServiceContext,
    ) -> Result<Poll> {
        let module = self.open(actor, id, services).await?;
        self.access.require(actor, VOTE, module.scope).await?;
        let account =
            person(actor).ok_or_else(|| Error::permission_denied("activity_poll.person_required"))?;
        if !options(&module).iter().any(|option| option == choice) {
            return Err(Error::validation(
                "activity_poll.choice_unknown",
                vec![FieldError::new("choice", "one_of")],
            ));
        }
        sqlx::query(sql(format!(
            "insert into {} (course_module_id, account_id, choice) values ($1, $2, $3)
             on conflict (course_module_id, account_id) do update set choice = excluded.choice, voted_at = now()",
            self.table("vote")
        )))
        .bind(id.as_uuid())
        .bind(account.as_uuid())
        .bind(choice)
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        self.progress.notify_submission(id, account).await?;
        self.poll(actor, id, services).await
    }
}
