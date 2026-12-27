---
title: Notifications
description: Every type of notification, the channels it can use and whether people can turn it off.
sidebar:
  order: 5
---

<!-- Generated from the declarations of Kampus 0.1.0; do not edit. -->

People choose the channels of each type in their notification preferences; a **required** type cannot be turned off.

## `enrol`

Method instances, enrolments and requests to join.

| Type | What it tells | Channels | Required |
| --- | --- | --- | --- |
| `enrol.request_approved` | Your request to join a course was approved | `inbox`, `email` | no |
| `enrol.request_rejected` | Your request to join a course was rejected | `inbox`, `email` | no |

## `records`

Academic records: the grade records of a course, their categories and the grades people get.

| Type | What it tells | Channels | Required |
| --- | --- | --- | --- |
| `records.grade_posted` | You have a new grade | `inbox` | no |

## `progress`

Progress: whether a person has done what a course module asks, derived from rules and kept apart from teacher decisions.

| Type | What it tells | Channels | Required |
| --- | --- | --- | --- |
| `progress.state_decided` | A teacher decided your progress on an activity | `inbox` | no |
| `progress.course_completed` | You completed a course | `inbox` | no |

## `notify`

Notifications: types declared by modules, the inbox of each person and their preferences, and messaging.

| Type | What it tells | Channels | Required |
| --- | --- | --- | --- |
| `notify.message_received` | You received a message | `inbox`, `push` | no |

## `reports`

Reports: those the modules offer, read a page at a time, put in a file and sent by email.

| Type | What it tells | Channels | Required |
| --- | --- | --- | --- |
| `reports.sent` | A report that is sent to you is ready | `inbox`, `email` | no |
| `reports.not_sent` | A report you have sent did not reach everybody | `inbox` | no |
| `reports.stopped` | A report you had sent is no longer sent | `inbox` | no |

## `plugins`

Plugins: packages installed on a running campus, what they were granted and how they do.

| Type | What it tells | Channels | Required |
| --- | --- | --- | --- |
| `plugins.disabled_by_failures` | A plugin was disabled because it kept failing | `inbox`, `email` | no |

## `activity_assignment`

Work people hand in, to be read and graded.

| Type | What it tells | Channels | Required |
| --- | --- | --- | --- |
| `activity_assignment.work_handed_in` | Somebody handed in work that you grade | — | no |
| `activity_assignment.work_returned` | Your work was given back | `inbox`, `email` | no |
| `activity_assignment.work_commented` | Your work has new comments | `inbox` | no |
| `activity_assignment.dates_given` | You have other dates in an assignment | `inbox` | no |
| `activity_assignment.due_soon` | An assignment you have not handed in is due soon | `inbox` | no |

## `activity_survey`

Questions to a group of people, with a name or without one.

| Type | What it tells | Channels | Required |
| --- | --- | --- | --- |
| `activity_survey.reminder` | A survey waits for your answers | `inbox`, `email` | no |
