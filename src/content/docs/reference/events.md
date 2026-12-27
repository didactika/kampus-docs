---
title: Events
description: Every event Kampus publishes, its version, its fields and whether it is audited.
sidebar:
  order: 4
---

<!-- Generated from the declarations of Kampus 0.1.0; do not edit. -->

Modules publish events after their changes commit; listeners in other modules and plugins react to them. **Personal fields** are removed when the person is forgotten; **audited** events are kept in the audit log.

## `events`

Events with their outbox, listeners and the audit log.

| Event | Version | What happened | Fields | Personal fields | Audited |
| --- | --- | --- | --- | --- | --- |
| `events.any` | 1 | Any event: a listener of it receives every event; it is never published | — | — | no |
| `events.deliveries_retried` | 1 | Someone had failed deliveries run again | `listener`, `event`, `deliveries` | — | yes |

## `tasks`

Durable job queue and schedules.

| Event | Version | What happened | Fields | Personal fields | Audited |
| --- | --- | --- | --- | --- | --- |
| `tasks.job_retried` | 1 | Someone had a failed job done again | `job`, `type` | — | yes |
| `tasks.job_cancelled` | 1 | Someone cancelled a job | `job`, `type` | — | yes |
| `tasks.schedule_changed` | 1 | Someone changed when a job is done | `type`, `before`, `after` | — | yes |
| `tasks.schedule_run` | 1 | Someone had a scheduled job done outside its schedule | `job`, `type` | — | yes |

## `access`

Scopes, principals, roles, grants, overrides and permission checks.

| Event | Version | What happened | Fields | Personal fields | Audited |
| --- | --- | --- | --- | --- | --- |
| `access.scope_created` | 1 | A scope was made | `scope`, `kind`, `parent` | — | no |
| `access.scope_moved` | 1 | A scope moved under another one, with everything below it | `scope`, `from`, `parent` | — | no |
| `access.scope_frozen` | 1 | A scope was frozen or open again | `scope`, `frozen` | — | yes |
| `access.scope_deleted` | 1 | A scope was deleted with the grants and overrides in it and below it | `scope`, `kind` | — | no |
| `access.grant_created` | 1 | A role was granted to someone in a scope, until the moment it says if it ends | `grant`, `role`, `scope`, `principal`, `module`, `valid_from`, `valid_until` | `principal` | yes |
| `access.grant_updated` | 1 | A role someone holds starts or ends at another moment, and `before` is the period it had | `grant`, `role`, `scope`, `principal`, `module`, `valid_from`, `valid_until`, `before` | `principal` | yes |
| `access.grant_removed` | 1 | A role was taken from someone in a scope | `grant`, `role`, `scope`, `principal`, `module` | `principal` | yes |
| `access.override_changed` | 1 | The value of a permission for a role changed in a scope | `scope`, `role`, `permission`, `before`, `value` | — | yes |
| `access.role_created` | 1 | A role was made from a template | `role`, `template` | — | yes |
| `access.role_updated` | 1 | A role changed: its name, where it is granted, whom it may act on, its permissions or the second factor it asks for | `role`, `what` | — | yes |
| `access.role_deleted` | 1 | A role nobody held was deleted, with its overrides | `role`, `short_name`, `template` | — | yes |
| `access.view_as_started` | 1 | Someone began to see a scope as a role, until the moment it says at the latest | `session`, `scope`, `role`, `expires_at` | — | yes |
| `access.view_as_ended` | 1 | Someone stopped seeing a scope as a role | `session`, `scope`, `role` | — | yes |

## `settings`

Typed settings resolved through the scope tree.

| Event | Version | What happened | Fields | Personal fields | Audited |
| --- | --- | --- | --- | --- | --- |
| `settings.changed` | 1 | A setting changed in a scope | `key`, `scope` | — | yes |

## `identity`

Accounts, credentials, sign-in, second factors, sessions and API tokens.

| Event | Version | What happened | Fields | Personal fields | Audited |
| --- | --- | --- | --- | --- | --- |
| `identity.account_created` | 1 | An account was made without an invitation, in the status it says | `account`, `kind`, `status` | `account` | yes |
| `identity.account_invited` | 1 | A person was invited to the campus | `account` | `account` | yes |
| `identity.account_confirmed` | 1 | An account became active for the first time | `account` | `account` | yes |
| `identity.account_suspended` | 1 | An account was suspended and its sessions and tokens ended | `account` | `account` | yes |
| `identity.account_reactivated` | 1 | A suspended account is active again | `account` | `account` | yes |
| `identity.account_deletion_scheduled` | 1 | An account will be deleted when its grace period ends | `account`, `due_at` | `account` | yes |
| `identity.account_deletion_cancelled` | 1 | The scheduled deletion of an account was cancelled | `account` | `account` | yes |
| `identity.account_deleted` | 1 | An account was deleted and only its tombstone stays | `account` | `account` | yes |
| `identity.signed_in` | 1 | A person signed in, with a second factor or without it | `account`, `second_factor` | `account` | yes |
| `identity.sign_in_failed` | 1 | Someone did not prove who they are, at the step it says | `account`, `step` | `account` | yes |
| `identity.second_factor_added` | 1 | A person added a second factor | `account`, `factor`, `kind` | `account` | yes |
| `identity.second_factor_removed` | 1 | A person removed a second factor | `account`, `factor` | `account` | yes |
| `identity.second_factors_reset` | 1 | The administration took the second factors and the recovery codes of a person away, and their sessions ended | `account` | `account` | yes |
| `identity.recovery_used` | 1 | A person set a new password with a recovery link | `account` | `account` | yes |
| `identity.token_created` | 1 | An API token was made for an account | `account`, `token`, `expires_at` | `account` | yes |
| `identity.token_revoked` | 1 | An API token was revoked | `account`, `token` | `account` | yes |

## `files`

Uploads, de-duplicated storage and permission-checked serving of files.

| Event | Version | What happened | Fields | Personal fields | Audited |
| --- | --- | --- | --- | --- | --- |
| `files.uploaded` | 1 | A file finished uploading into an area and waits to be attached | `file`, `area`, `size`, `media_type` | — | no |
| `files.attached` | 1 | A file was attached to the record that owns it | `file`, `area` | — | no |
| `files.detached` | 1 | A file was detached from its owner and deleted | `file`, `area` | — | no |
| `files.converted` | 1 | A conversion of some content, such as a thumbnail, finished | `conversion`, `kind`, `blob` | — | no |

## `customise`

Terminology, feature flags, custom fields, layouts, menus and themes resolved through the scope tree.

| Event | Version | What happened | Fields | Personal fields | Audited |
| --- | --- | --- | --- | --- | --- |
| `customise.changed` | 1 | A customisation changed in a scope | `kind`, `object`, `scope` | — | yes |
| `customise.rule_failed` | 1 | A rule failed to run its actions for an event | `rule`, `event`, `error` | — | yes |

## `users`

Profiles, preferences and system groups.

| Event | Version | What happened | Fields | Personal fields | Audited |
| --- | --- | --- | --- | --- | --- |
| `users.system_group_members_changed` | 1 | The members of a system group changed | `group` | — | no |
| `users.system_group_deleted` | 1 | A system group was deleted, with its memberships | `group`, `code` | — | yes |
| `users.profile_updated` | 1 | The profile of a person changed: which fields, `picture` among them, without their values | `account`, `fields` | `account` | yes |

## `courses`

Categories, courses, sections, groups and group sets.

| Event | Version | What happened | Fields | Personal fields | Audited |
| --- | --- | --- | --- | --- | --- |
| `courses.course_created` | 1 | A course was created | `course`, `category` | — | no |
| `courses.course_state_changed` | 1 | A course moved to another state of its lifecycle | `course`, `from`, `to` | — | yes |
| `courses.course_deleted` | 1 | A course was deleted with everything it owns | `course` | — | yes |

## `enrol`

Method instances, enrolments and requests to join.

| Event | Version | What happened | Fields | Personal fields | Audited |
| --- | --- | --- | --- | --- | --- |
| `enrol.enrolment_created` | 1 | Someone was enrolled in a course | `enrolment`, `course`, `account`, `instance` | — | no |
| `enrol.enrolment_updated` | 1 | The status or period of an enrolment changed | `enrolment`, `course`, `account`, `status` | — | no |
| `enrol.enrolment_removed` | 1 | An enrolment was removed | `enrolment`, `course`, `account` | — | yes |
| `enrol.request_created` | 1 | Someone asked to join a course | `request`, `course`, `account` | `account` | no |
| `enrol.request_decided` | 1 | A request to join a course was approved or rejected | `request`, `course`, `account`, `approved` | `account` | yes |

## `activities`

Course modules: activities and materials placed in the sections of a course.

| Event | Version | What happened | Fields | Personal fields | Audited |
| --- | --- | --- | --- | --- | --- |
| `activities.module_created` | 1 | A course module was added to a section | `module`, `section`, `type` | — | no |
| `activities.module_updated` | 1 | A course module changed | `module`, `section`, `type` | — | no |
| `activities.module_moved` | 1 | A course module moved to another place | `module`, `section`, `type` | — | no |
| `activities.module_deleted` | 1 | A course module went to the recycle bin | `module`, `section`, `type` | — | no |
| `activities.module_restored` | 1 | A course module came back from the recycle bin | `module`, `section`, `type` | — | no |
| `activities.module_reset` | 1 | What people did in a course module was taken away, to start again | `module`, `section`, `type` | — | yes |
| `activities.module_purged` | 1 | A course module was removed for good | `module`, `section`, `type` | — | no |
| `activities.exception_changed` | 1 | An exception of a course module for a person or a group was granted, changed or removed | `module`, `section`, `type`, `account`, `group` | `account` | no |
| `activities.conditions_changed` | 1 | The access conditions of a course module or a section changed | `module`, `section` | — | yes |

## `records`

Academic records: the grade records of a course, their categories and the grades people get.

| Event | Version | What happened | Fields | Personal fields | Audited |
| --- | --- | --- | --- | --- | --- |
| `records.record_created` | 1 | A grade record was added to a course | `record`, `course` | — | no |
| `records.record_updated` | 1 | A grade record changed | `record`, `course` | — | no |
| `records.record_deleted` | 1 | A grade record was deleted | `record`, `course` | — | no |
| `records.grade_changed` | 1 | The grade of a person on a record changed | `record`, `course`, `account` | `account` | no |
| `records.overridden` | 1 | The grade of a person was overridden, or its override removed | `record`, `course`, `account` | `account` | yes |
| `records.total_changed` | 1 | A total of a person changed with the grades it adds up | `record`, `course`, `account` | `account` | no |
| `records.locked` | 1 | A record or a grade was locked or unlocked | `record`, `course` | `account` | yes |

## `progress`

Progress: whether a person has done what a course module asks, derived from rules and kept apart from teacher decisions.

| Event | Version | What happened | Fields | Personal fields | Audited |
| --- | --- | --- | --- | --- | --- |
| `progress.activity_changed` | 1 | The state of a person on a course module changed | `module`, `course`, `account`, `state` | `account` | no |
| `progress.rules_changed` | 1 | The rules of a course module changed | `module`, `course` | — | no |
| `progress.exception_changed` | 1 | A teacher decided the state of a person on a course module, or removed the decision | `module`, `course`, `account` | `account` | yes |
| `progress.course_completed` | 1 | A person completed a course | `course`, `account` | `account` | yes |
| `progress.course_revoked` | 1 | The completion of a course by a person was revoked | `course`, `account` | `account` | yes |
| `progress.criteria_changed` | 1 | What a course requires changed | `course` | — | yes |
| `progress.approved` | 1 | Someone of a role approved a person for a criterion of a course | `course`, `criterion`, `account` | `account` | yes |
| `progress.prerequisites_changed` | 1 | The courses a course requires first changed | `course` | — | yes |

## `notify`

Notifications: types declared by modules, the inbox of each person and their preferences, and messaging.

| Event | Version | What happened | Fields | Personal fields | Audited |
| --- | --- | --- | --- | --- | --- |
| `notify.delivered` | 1 | A notification was delivered to the inbox of a person | `notification`, `type`, `recipient` | `recipient` | no |
| `notify.delivery_dead` | 1 | The delivery of a notification by email or push was given up | `notification`, `type`, `recipient`, `channel`, `error` | `recipient` | no |

## `calendar`

Calendar: entries of campuses, courses and people, and the dates of activities.

| Event | Version | What happened | Fields | Personal fields | Audited |
| --- | --- | --- | --- | --- | --- |
| `calendar.entry_created` | 1 | A calendar entry was created | `entry` | — | no |
| `calendar.entry_updated` | 1 | A calendar entry changed | `entry` | — | no |
| `calendar.entry_deleted` | 1 | A calendar entry was deleted | `entry` | — | no |
| `calendar.subscription_refreshed` | 1 | A calendar a scope subscribes to was read again | `subscription`, `added`, `changed`, `removed` | — | no |
| `calendar.feed_created` | 1 | A personal calendar feed was made | `feed`, `account` | `account` | yes |
| `calendar.feed_revoked` | 1 | A personal calendar feed was revoked | `feed`, `account` | `account` | yes |

## `privacy`

Privacy: exports of personal data answered by each module, and the policies of a campus.

| Event | Version | What happened | Fields | Personal fields | Audited |
| --- | --- | --- | --- | --- | --- |
| `privacy.request_created` | 1 | A request for personal data was made | `request`, `account` | `account` | yes |
| `privacy.request_completed` | 1 | Every part of a request for personal data was answered | `request`, `account` | `account` | yes |
| `privacy.policy_published` | 1 | A new version of a policy was published | `policy`, `code`, `version` | — | yes |
| `privacy.policy_accepted` | 1 | A person accepted a version of a policy | `policy`, `version`, `account` | `account` | yes |
| `privacy.request_decided` | 1 | A deletion of personal data was approved or rejected | `request`, `account`, `approved` | `account` | yes |
| `privacy.account_erased` | 1 | The personal data of an account was erased | `request`, `account` | `account` | yes |
| `privacy.hold_placed` | 1 | A legal hold was placed | `hold`, `account`, `campus` | `account` | yes |
| `privacy.hold_released` | 1 | A legal hold was released | `hold` | — | yes |
| `privacy.data_purged` | 1 | The data of a deleted account was purged when its retention period ended | `account`, `category` | `account` | yes |

## `plugins`

Plugins: packages installed on a running campus, what they were granted and how they do.

| Event | Version | What happened | Fields | Personal fields | Audited |
| --- | --- | --- | --- | --- | --- |
| `plugins.installed` | 1 | A plugin was installed, with what it was granted | `plugin`, `component`, `version`, `capabilities` | — | yes |
| `plugins.upgraded` | 1 | A new version of a plugin took the place of the one before | `plugin`, `component`, `version`, `from`, `capabilities` | — | yes |
| `plugins.enabled` | 1 | A plugin started to run | `plugin`, `component`, `version` | — | yes |
| `plugins.disabled` | 1 | A plugin stopped running; its data stays | `plugin`, `component`, `version`, `reason` | — | yes |
| `plugins.removed` | 1 | A plugin was removed with its data | `plugin`, `component`, `version` | — | yes |
| `plugins.failed` | 1 | A plugin failed several times in a row and was disabled | `plugin`, `component`, `version`, `kind`, `during` | — | yes |
| `plugins.publisher_added` | 1 | A publisher is trusted | `publisher`, `name` | — | yes |
| `plugins.publisher_removed` | 1 | A publisher is trusted no more | `publisher`, `name` | — | yes |

## `activity_assignment`

Work people hand in, to be read and graded.

| Event | Version | What happened | Fields | Personal fields | Audited |
| --- | --- | --- | --- | --- | --- |
| `activity_assignment.handed_in` | 1 | Somebody handed in their work in an assignment | `module`, `course`, `account` | `account` | no |
| `activity_assignment.returned` | 1 | The work of somebody was given back to go on with it | `module`, `course`, `account` | `account` | no |
| `activity_assignment.commented` | 1 | Something new was said of the work of somebody, whose grade stays as it was | `module`, `course`, `account` | `account` | no |

## `activity_choice`

A question with options to choose from.

| Event | Version | What happened | Fields | Personal fields | Audited |
| --- | --- | --- | --- | --- | --- |
| `activity_choice.answered` | 1 | Somebody chose in a choice, or changed what they had chosen | `module`, `course`, `account`, `options` | `account`, `options` | no |
| `activity_choice.withdrawn` | 1 | What somebody chose in a choice was taken away | `module`, `course`, `account`, `options` | `account`, `options` | no |

## `activity_forum`

Discussions of the people of a course.

| Event | Version | What happened | Fields | Personal fields | Audited |
| --- | --- | --- | --- | --- | --- |
| `activity_forum.message_written` | 1 | Somebody wrote a message in a forum | `module`, `course`, `discussion`, `message`, `account` | `account` | no |
| `activity_forum.message_edited` | 1 | A message of a forum changed | `module`, `course`, `discussion`, `message`, `account` | `account` | yes |
| `activity_forum.message_deleted` | 1 | A message of a forum was deleted | `module`, `course`, `discussion`, `message`, `account` | `account` | yes |
| `activity_forum.discussion_deleted` | 1 | A discussion of a forum was deleted with its messages | `module`, `course`, `discussion`, `account` | `account` | yes |
| `activity_forum.discussion_changed` | 1 | A discussion of a forum was put first, closed or opened again | `module`, `course`, `discussion`, `pinned`, `closed` | — | yes |

## `activity_survey`

Questions to a group of people, with a name or without one.

| Event | Version | What happened | Fields | Personal fields | Audited |
| --- | --- | --- | --- | --- | --- |
| `activity_survey.answered` | 1 | Somebody answered a survey, or changed what they had answered | `module`, `course`, `account` | `account` | no |
| `activity_survey.response_deleted` | 1 | A response of a survey was taken away | `module`, `course`, `response` | — | yes |
| `activity_survey.questions_changed` | 1 | The questions of a survey changed | `module`, `course`, `version` | — | no |
| `activity_survey.reminded` | 1 | Those who had not answered a survey were reminded | `module`, `course` | — | yes |
