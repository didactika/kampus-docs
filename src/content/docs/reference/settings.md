---
title: Settings
description: Every setting of Kampus, what it accepts, where it can be set and who may change it.
sidebar:
  order: 2
---

<!-- Generated from the declarations of Kampus 0.1.0; do not edit. -->

A setting is resolved through the scopes, from the platform down to the place where it is read; a lower scope overrides a higher one unless the higher one locks it. **Levels** are the scopes where it can be set.

## `identity`

Accounts, credentials, sign-in, second factors, sessions and API tokens.

| Setting | What it does | Accepts | Levels | Permission | Restart |
| --- | --- | --- | --- | --- | --- |
| `identity.self_sign_up` | Whether visitors may sign up by themselves | yes or no (default `false`) | `platform`, `campus` | `identity.policy.manage` | no |
| `identity.allowed_domains` | The email domains allowed to sign up, separated by commas; empty allows any | text up to 2000 characters | `platform`, `campus` | `identity.policy.manage` | no |
| `identity.password_min_length` | The shortest password | a whole number from 8 to 128 (default `12`) | `platform`, `campus` | `identity.policy.manage` | no |
| `identity.second_factor_required` | Whether every account needs a second factor | yes or no (default `false`) | `platform`, `campus` | `identity.policy.manage` | no |
| `identity.confirmation_hours` | How long a confirmation link lasts, in hours | a whole number from 1 to 168 (default `24`) | `platform`, `campus` | `identity.policy.manage` | no |
| `identity.invitation_days` | How long an invitation link lasts, in days | a whole number from 1 to 90 (default `7`) | `platform`, `campus` | `identity.policy.manage` | no |
| `identity.recovery_minutes` | How long a recovery link lasts, in minutes | a whole number from 5 to 1440 (default `30`) | `platform`, `campus` | `identity.policy.manage` | no |
| `identity.session_idle_hours` | How long a session lasts without being used, in hours | a whole number from 1 to 720 (default `8`) | `platform`, `campus` | `identity.policy.manage` | no |
| `identity.session_lifetime_days` | How long a session lasts at most, in days | a whole number from 1 to 365 (default `7`) | `platform`, `campus` | `identity.policy.manage` | no |
| `identity.step_up_minutes` | How old the last sign-in may be for a sensitive operation, in minutes | a whole number from 1 to 1440 (default `15`) | `platform`, `campus` | `identity.policy.manage` | no |
| `identity.token_default_days` | The lifetime of an API token when none is asked, in days | a whole number from 1 to 3650 (default `90`) | `platform`, `campus` | `identity.policy.manage` | no |
| `identity.token_max_days` | The longest lifetime of an API token, in days | a whole number from 1 to 3650 (default `365`) | `platform`, `campus` | `identity.policy.manage` | no |
| `identity.deletion_grace_days` | The grace period before a deletion runs, in days | a whole number from 0 to 365 (default `14`) | `platform`, `campus` | `identity.policy.manage` | no |
| `identity.attempt_retention_days` | How long sign-in attempts are kept, in days | a whole number from 1 to 3650 (default `30`) | `platform`, `campus` | `identity.policy.manage` | no |
| `identity.throttle_slow_after` | Failed sign-ins after which each new try waits longer | a whole number from 1 to 1000 (default `3`) | `platform`, `campus` | `identity.policy.manage` | no |
| `identity.throttle_lock_after` | Failed sign-ins after which sign-in locks | a whole number from 1 to 1000 (default `10`) | `platform`, `campus` | `identity.policy.manage` | no |
| `identity.throttle_lock_minutes` | How long a sign-in lock lasts, in minutes | a whole number from 1 to 1440 (default `15`) | `platform`, `campus` | `identity.policy.manage` | no |

## `files`

Uploads, de-duplicated storage and permission-checked serving of files.

| Setting | What it does | Accepts | Levels | Permission | Restart |
| --- | --- | --- | --- | --- | --- |
| `files.pending_files` | How many files a person may have sent and not used yet, each for a day at most | a whole number from 1 to 100000 (default `200`) | `platform`, `campus` | `files.quota.manage` | no |
| `files.pending_megabytes` | How many megabytes a person may have sent and not used yet; two files of the largest size an area accepts always fit | a whole number from 1 to 1048576 (default `2048`) | `platform`, `campus` | `files.quota.manage` | no |

## `customise`

Terminology, feature flags, custom fields, layouts, menus and themes resolved through the scope tree.

| Setting | What it does | Accepts | Levels | Permission | Restart |
| --- | --- | --- | --- | --- | --- |
| `customise.name` | The name of the campus, as its mail and its pages tell it | text up to 80 characters (default `Kampus`) | `platform`, `campus` | `customise.theme.manage` | no |
| `customise.page_sizes` | The sizes of page lists offer, separated by commas, when they set none of their own | text up to 60 characters (default `12, 24, 48, 96`) | `platform`, `campus` | `customise.layout.manage` | no |
| `customise.languages` | The languages installed, separated by commas | text up to 500 characters (default `en`) | `platform`, `campus` | `customise.language.manage` | no |
| `customise.default_language` | The language spoken to whoever has chosen none of the installed ones | text up to 16 characters (default `en`) | `platform`, `campus` | `customise.language.manage` | no |
| `customise.time_zone` | The time zone of the campus: when its days start, and the one of whoever has chosen none | text up to undefined characters (default `UTC`) | `platform`, `campus` | `customise.language.manage` | no |

## `courses`

Categories, courses, sections, groups and group sets.

| Setting | What it does | Accepts | Levels | Permission | Restart |
| --- | --- | --- | --- | --- | --- |
| `courses.group_mode` | Whether people work in groups: none, separate (each group on its own) or visible | one of `none`, `separate`, `visible` (default `none`) | `course`, `section`, `activity` | `courses.groups.manage` | no |
| `courses.outline` | How the content of a course presents its sections and activities: an installed outline plugin | an installed plugin of the type `outline` (default `outline_sections`) | `platform`, `campus`, `category`, `course` | `courses.course.update` | no |
| `courses.catalogue_view` | How the catalogue lays its courses out: as a grid of cards or as a list | one of `grid`, `list` (default `grid`) | `platform`, `tenant`, `campus`, `category` | `courses.category.manage` | no |
| `courses.catalogue_size` | How many courses a page of the catalogue holds when the reader chooses none | a whole number from 1 to 500 (default `12`) | `platform`, `tenant`, `campus`, `category` | `courses.category.manage` | no |

## `activities`

Course modules: activities and materials placed in the sections of a course.

| Setting | What it does | Accepts | Levels | Permission | Restart |
| --- | --- | --- | --- | --- | --- |
| `activities.visit_retention_days` | How many days is kept who opened each course and activity, and when; 0 keeps it | a whole number from 0 to 3650 (default `365`) | `platform`, `campus` | `activities.module.manage` | no |

## `records`

Academic records: the grade records of a course, their categories and the grades people get.

| Setting | What it does | Accepts | Levels | Permission | Restart |
| --- | --- | --- | --- | --- | --- |
| `records.display` | How grades are shown: as points, percentages or letters | one of `points`, `percentage`, `letter` (default `points`) | `campus`, `category`, `course` | `records.manage` | no |
| `records.decimals` | How many decimals the numbers of grades show | a whole number from 0 to 5 (default `2`) | `campus`, `category`, `course` | `records.manage` | no |

## `progress`

Progress: whether a person has done what a course module asks, derived from rules and kept apart from teacher decisions.

| Setting | What it does | Accepts | Levels | Permission | Restart |
| --- | --- | --- | --- | --- | --- |
| `progress.notify` | Whether the people of a course are told when they complete it or a teacher decides their progress | yes or no (default `true`) | `campus`, `category`, `course` | `progress.manage` | no |

## `notify`

Notifications: types declared by modules, the inbox of each person and their preferences, and messaging.

| Setting | What it does | Accepts | Levels | Permission | Restart |
| --- | --- | --- | --- | --- | --- |
| `notify.messaging` | Who may write to whom: people who take part in a course together, anyone of the campus, or nobody | one of `course`, `campus`, `nobody` (default `course`) | `campus` | `notify.defaults.manage` | no |
| `notify.message_retention_days` | How many days messages are kept before they are removed; 0 keeps them until every member deletes them | a whole number from 0 to 3650 (default `0`) | `campus` | `notify.defaults.manage` | no |
| `notify.notification_retention_days` | How many days notifications are kept before they are removed, read or not; 0 keeps them | a whole number from 0 to 3650 (default `365`) | `platform`, `campus` | `notify.defaults.manage` | no |

## `plugins`

Plugins: packages installed on a running campus, what they were granted and how they do.

| Setting | What it does | Accepts | Levels | Permission | Restart |
| --- | --- | --- | --- | --- | --- |
| `plugins.allow_unsigned` | Take packages nobody signed, for whoever develops plugins; nothing says who made them | yes or no (default `false`) | `platform`, `campus` | `plugins.manage` | no |

## `activity_assignment`

Work people hand in, to be read and graded.

| Setting | What it does | Accepts | Levels | Permission | Restart |
| --- | --- | --- | --- | --- | --- |
| `activity_assignment.campus_declaration` | What people accept when they declare that the work they hand in is their own | text up to 2000 characters | `platform`, `campus` | `activity_assignment.declaration.manage` | no |

## `activity_folder`

Files kept together in folders.

| Setting | What it does | Accepts | Levels | Permission | Restart |
| --- | --- | --- | --- | --- | --- |
| `activity_folder.archive_max_mb` | The largest folder downloaded in one file, in megabytes; with 0, none is | a whole number from 0 to 10000 (default `500`) | `platform`, `campus` | `files.quota.manage` | no |

## `activity_forum`

Discussions of the people of a course.

| Setting | What it does | Accepts | Levels | Permission | Restart |
| --- | --- | --- | --- | --- | --- |
| `activity_forum.edit_minutes` | For how many minutes people may change or delete what they wrote in a forum; with 0, never | a whole number from 0 to 10080 (default `30`) | `platform`, `tenant`, `campus`, `category`, `course` | `courses.course.update` | no |

## `activity_link`

A link to another site.

| Setting | What it does | Accepts | Levels | Permission | Restart |
| --- | --- | --- | --- | --- | --- |
| `activity_link.embed_sites` | The sites a link may show inside the page, one per line; *.example.org is any subdomain | text up to 5000 characters | `platform`, `campus` | `activity_link.sites.manage` | no |
