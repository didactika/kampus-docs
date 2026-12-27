---
title: Files, privacy and commands
description: The areas files are kept in, the personal data each component keeps, the preferences of a person and the commands for the operator.
sidebar:
  order: 10
---

<!-- Generated from the declarations of Kampus 0.1.0; do not edit. -->

What each component keeps, and what the operator can run. A **privacy handler** exports and erases the personal data it names when a person asks for it. How a plugin declares them is in [files](/plugin-developers/apis/files/), [privacy](/plugin-developers/apis/privacy/), [settings](/plugin-developers/apis/settings/#preferences-of-a-person) and [commands](/plugin-developers/apis/commands/).

## `events`

Events with their outbox, listeners and the audit log.

### Personal data

| Handler | What it keeps, and why |
| --- | --- |
| `events.actions` | What the person did and what was done to their account that the audit log records |

### Commands

| Command | What it does |
| --- | --- |
| `kampus-server events deliveries [state]` | List the latest deliveries in a state: pending, done or dead (the default) |
| `kampus-server events replay [event]` | Run the dead deliveries again, of one event or all |
| `kampus-server events listener <module> <name> <on-or-off>` | Turn a listener off or on; while off its deliveries wait |
| `kampus-server events audit` | Show the latest entries of the audit log |

## `tasks`

Durable job queue and schedules.

### Commands

| Command | What it does |
| --- | --- |
| `kampus-server tasks jobs [state]` | List the latest jobs, optionally in one state (queued, running, succeeded, failed, cancelled) |
| `kampus-server tasks job <id>` | Show a job with its attempts |
| `kampus-server tasks retry <id>` | Queue a failed job again |
| `kampus-server tasks cancel <id>` | Cancel a job; a running one stops at its next step |
| `kampus-server tasks schedules` | List the schedules with their rules and next runs |
| `kampus-server tasks schedule <job> <cron> <time-zone> [on-or-off]` | Change the rule of a schedule, or turn it on or off |
| `kampus-server tasks run <job>` | Run a scheduled job now, outside its rule |

## `access`

Scopes, principals, roles, grants, overrides and permission checks.

### Personal data

| Handler | What it keeps, and why |
| --- | --- |
| `access.roles` | The roles the person holds and where, and what they changed in the access of others |

## `settings`

Typed settings resolved through the scope tree.

### Personal data

| Handler | What it keeps, and why |
| --- | --- |
| `settings.changes` | The settings the person changed, and when |

### Commands

| Command | What it does |
| --- | --- |
| `kampus-server settings list` | List the declared settings with their defaults and levels |
| `kampus-server settings get <key> <scope>` | Show the value of a setting in a scope and where it comes from |
| `kampus-server settings set <key> <scope> <value> [locked]` | Set a setting in a scope, with a JSON value (true, 12, "text"), optionally locked |
| `kampus-server settings unset <key> <scope>` | Remove the value of a setting in a scope, so it comes from above again |
| `kampus-server settings history <key> <scope>` | Show the changes of a setting in a scope |

## `identity`

Accounts, credentials, sign-in, second factors, sessions and API tokens.

### Personal data

| Handler | What it keeps, and why |
| --- | --- |
| `identity.account` | Who the person is for the campus, how they sign in and from where |

### Commands

| Command | What it does |
| --- | --- |
| `kampus-server identity purge` | Remove expired one-time tokens and sessions, and sign-in attempts past their retention |

## `files`

Uploads, de-duplicated storage and permission-checked serving of files.

### Personal data

| Handler | What it keeps, and why |
| --- | --- |
| `files.uploads` | The files the person uploaded and the room they take |

## `customise`

Terminology, feature flags, custom fields, layouts, menus and themes resolved through the scope tree.

### File areas

| Area | What it holds | Largest file | Types | Permission to upload |
| --- | --- | --- | --- | --- |
| `customise.brand` | The logo and the mark of a scope | 1 MB | `image/png`, `image/jpeg`, `image/webp` | `customise.theme.manage` |

### Personal data

| Handler | What it keeps, and why |
| --- | --- |
| `customise.pages` | The pages the person arranged for themselves, and where the campus names them in its customisation |

## `users`

Profiles, preferences and system groups.

### File areas

| Area | What it holds | Largest file | Types | Permission to upload |
| --- | --- | --- | --- | --- |
| `users.picture` | The profile picture of a person | 5 MB | `image/png`, `image/jpeg`, `image/gif`, `image/webp` | `users.profile.update_own` |

### Personal data

| Handler | What it keeps, and why |
| --- | --- |
| `users.profile` | The name, picture, language and preferences of the person, and the system groups they are in |

## `courses`

Categories, courses, sections, groups and group sets.

### Personal data

| Handler | What it keeps, and why |
| --- | --- |
| `courses.groups` | The groups of courses the person is in, the courses they own, the marks they put on their courses and the searches they saved for others |

## `enrol`

Method instances, enrolments and requests to join.

### Personal data

| Handler | What it keeps, and why |
| --- | --- |
| `enrol.enrolments` | The courses the person takes or took part in, and how they asked to join them |

### Commands

| Command | What it does |
| --- | --- |
| `kampus-server enrol sync` | Bring the enrolments of every system group instance in step with its group |
| `kampus-server enrol run-expiry` | Apply the expiry rule to the enrolments whose end has passed |

## `activities`

Course modules: activities and materials placed in the sections of a course.

### File areas

| Area | What it holds | Largest file | Types | Permission to upload |
| --- | --- | --- | --- | --- |
| `activities.material` | The file of a material | 100 MB | `*/*` | `activities.module.manage` |
| `activities.content` | The pictures and files inside the text of an activity or a material | 100 MB | `*/*` | `activities.module.manage` |

### Personal data

| Handler | What it keeps, and why |
| --- | --- |
| `activities.exceptions` | The dates, time and attempts agreed with the person for some course modules, and why |
| `activities.visits` | When the person opened each course and activity, so their teachers know whether they need help |

## `records`

Academic records: the grade records of a course, their categories and the grades people get.

### File areas

| Area | What it holds | Largest file | Types | Permission to upload |
| --- | --- | --- | --- | --- |
| `records.export` | An export of the grades of a course | 256 MB | `text/csv` | `records.export` |

### Personal data

| Handler | What it keeps, and why |
| --- | --- |
| `records.grades` | Grades and the history of the changes to them |

## `progress`

Progress: whether a person has done what a course module asks, derived from rules and kept apart from teacher decisions.

### Personal data

| Handler | What it keeps, and why |
| --- | --- |
| `progress.activity` | What the person has done on course modules and decisions about it |

## `notify`

Notifications: types declared by modules, the inbox of each person and their preferences, and messaging.

### File areas

| Area | What it holds | Largest file | Types | Permission to upload |
| --- | --- | --- | --- | --- |
| `notify.message` | The files attached to a message | 10 MB | `image/*`, `application/pdf`, `text/plain`, `text/csv`, `application/zip`, `application/vnd.openxmlformats-officedocument.wordprocessingml.document`, `application/vnd.openxmlformats-officedocument.spreadsheetml.sheet`, `application/vnd.openxmlformats-officedocument.presentationml.presentation`, `application/vnd.oasis.opendocument.text`, `application/vnd.oasis.opendocument.spreadsheet`, `application/vnd.oasis.opendocument.presentation` | `notify.message.attach` |

### Personal data

| Handler | What it keeps, and why |
| --- | --- |
| `notify.notifications` | Notifications, choices about them, devices, conversations, messages and blocks |

## `calendar`

Calendar: entries of campuses, courses and people, and the dates of activities.

### Personal data

| Handler | What it keeps, and why |
| --- | --- |
| `calendar.entries` | Personal calendar entries and the feeds they are read from |

## `reports`

Reports: those the modules offer, read a page at a time, put in a file and sent by email.

### File areas

| Area | What it holds | Largest file | Types | Permission to upload |
| --- | --- | --- | --- | --- |
| `reports.export` | A report taken to a file | 256 MB | `text/csv` | `reports.export` |

### Personal data

| Handler | What it keeps, and why |
| --- | --- |
| `reports.exports` | The reports a person took to a file, for a week, and those they have sent or are sent |

## `privacy`

Privacy: exports of personal data answered by each module, and the policies of a campus.

### File areas

| Area | What it holds | Largest file | Types | Permission to upload |
| --- | --- | --- | --- | --- |
| `privacy.package` | The package of an export of personal data | 512 MB | `application/json` | `privacy.request.manage` |

### Personal data

| Handler | What it keeps, and why |
| --- | --- |
| `privacy.acceptances` | Which version of each policy the person accepted, and when |

## `plugins`

Plugins: packages installed on a running campus, what they were granted and how they do.

### File areas

| Area | What it holds | Largest file | Types | Permission to upload |
| --- | --- | --- | --- | --- |
| `plugins.files` | Files kept by plugins | 1 MB | `image/png`, `image/jpeg`, `image/gif`, `image/webp`, `application/pdf`, `application/json`, `text/plain`, `text/csv`, `application/octet-stream` | `plugins.manage` |

## `activity_assignment`

Work people hand in, to be read and graded.

### File areas

| Area | What it holds | Largest file | Types | Permission to upload |
| --- | --- | --- | --- | --- |
| `activity_assignment.work` | The files people hand in | 500 MB | `*/*` | `activity_assignment.submit` |
| `activity_assignment.feedback` | The files given back with a grade | 500 MB | `*/*` | `activity_assignment.grade` |

### Personal data

| Handler | What it keeps, and why |
| --- | --- |
| `activity_assignment.work` | The work the person handed in, to grade it and to show how it was graded |

## `activity_choice`

A question with options to choose from.

### Personal data

| Handler | What it keeps, and why |
| --- | --- |
| `activity_choice.answers` | What the person chose, to count it and to give them the place they asked for |

## `activity_folder`

Files kept together in folders.

### File areas

| Area | What it holds | Largest file | Types | Permission to upload |
| --- | --- | --- | --- | --- |
| `activity_folder.files` | The files of a folder | 100 MB | `*/*` | `activity_folder.files.manage` |

## `activity_forum`

Discussions of the people of a course.

### File areas

| Area | What it holds | Largest file | Types | Permission to upload |
| --- | --- | --- | --- | --- |
| `activity_forum.files` | The files of the messages of a forum | 500 MB | `*/*` | `activity_forum.message.answer` |

### Personal data

| Handler | What it keeps, and why |
| --- | --- |
| `activity_forum.messages` | What the person wrote in the forums of their courses, and what they have read there |

## `activity_survey`

Questions to a group of people, with a name or without one.

### Personal data

| Handler | What it keeps, and why |
| --- | --- |
| `activity_survey.responses` | What the person answered with their name and which surveys they took part in, to know what a group thinks and who is missing |
