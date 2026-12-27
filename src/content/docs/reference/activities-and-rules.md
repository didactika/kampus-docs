---
title: Activities, conditions and rules
description: The types of activity with their settings, the kinds of access condition, the rules of progress and the actions of rules.
sidebar:
  order: 8
---

<!-- Generated from the declarations of Kampus 0.1.0; do not edit. -->

What the sections of a course hold, what may be required before a person enters, and what a rule of the campus can do. How a plugin adds a type or a condition is in [activity types](/plugin-developers/types/activity/), and an action in [customisation](/plugin-developers/apis/customisation/#actions-for-rules).

## `courses`

Categories, courses, sections, groups and group sets.

### Actions of rules

| Action | What it does | Filled in by whoever writes the rule | Fields the event must have | Permission |
| --- | --- | --- | --- | --- |
| `courses.add_to_group` | Adds the account of the event to a group; the membership belongs to rules | `group` (required): text up to 36 characters | `account` | `courses.groups.manage` |

## `activities`

Course modules: activities and materials placed in the sections of a course.

### Types of activity

| Type | What it is | Kind | Supports | Settings |
| --- | --- | --- | --- | --- |
| `activities.page` | A page of text | material | `copy` | `content`: text up to 100000 characters |
| `activities.file` | A file to download | material | `copy`, `files` | `display`: one of `page`, `download` (default `page`) |

### Access conditions

| Condition | What it asks |
| --- | --- |
| `activities.date` | From a moment, until a moment, or between both |
| `activities.group` | Belonging to a group, to one of the groups of a set, or to any group of the course |
| `activities.profile` | A field of the profile of the person is, is not, contains, starts or ends with a value, or is empty |

## `records`

Academic records: the grade records of a course, their categories and the grades people get.

### Access conditions

| Condition | What it asks |
| --- | --- |
| `records.grade` | A grade of the course is at least a percentage of its range, below one, or between both |

## `progress`

Progress: whether a person has done what a course module asks, derived from rules and kept apart from teacher decisions.

### Access conditions

| Condition | What it asks |
| --- | --- |
| `progress.state` | Another course module of the course is done, not done, passed or failed |

## `activity_assignment`

Work people hand in, to be read and graded.

### Types of activity

| Type | What it is | Kind | Supports | Settings |
| --- | --- | --- | --- | --- |
| `activity_assignment` | Work people hand in, to be read and graded | activity | `copy`, `exceptions`, `submissions`, `grading`, `groups` | `about`: text up to 100000 characters<br/>`opens_at`: text up to undefined characters<br/>`due_at`: text up to undefined characters<br/>`cutoff_at`: text up to undefined characters<br/>`hand_in`: one of `files`, `text`, `both` (default `files`)<br/>`max_files`: a whole number from 1 to 50 (default `5`)<br/>`max_file_mb`: a whole number from 1 to 500 (default `50`)<br/>`file_kinds`: text up to 200 characters<br/>`max_words`: a whole number from 0 to 100000 (default `0`)<br/>`drafts`: yes or no (default `false`)<br/>`declaration`: yes or no (default `false`)<br/>`declaration_text`: text up to 2000 characters<br/>`max_grade`: text up to 1000 characters (default `100`)<br/>`pass_grade`: text up to 1000 characters |

## `activity_choice`

A question with options to choose from.

### Types of activity

| Type | What it is | Kind | Supports | Settings |
| --- | --- | --- | --- | --- |
| `activity_choice` | A question with options to choose from | activity | `copy`, `exceptions`, `submissions`, `groups` | `about`: text up to 20000 characters<br/>`options`: text up to 100 characters (default ``)<br/>`several`: yes or no (default `false`)<br/>`change`: yes or no (default `true`)<br/>`show_left`: yes or no (default `true`)<br/>`opens_at`: text up to undefined characters<br/>`closes_at`: text up to undefined characters<br/>`results`: one of `never`, `after_answering`, `after_closing`, `always` (default `after_answering`)<br/>`named`: yes or no (default `false`) |

## `activity_folder`

Files kept together in folders.

### Types of activity

| Type | What it is | Kind | Supports | Settings |
| --- | --- | --- | --- | --- |
| `activity_folder` | Files kept together in folders | material | `copy` | `about`: text up to 20000 characters<br/>`expanded`: yes or no (default `true`)<br/>`archive`: yes or no (default `true`) |

## `activity_forum`

Discussions of the people of a course.

### Types of activity

| Type | What it is | Kind | Supports | Settings |
| --- | --- | --- | --- | --- |
| `activity_forum` | Discussions, announcements, or questions everybody answers | activity | `copy`, `exceptions`, `submissions`, `groups` | `about`: text up to 100000 characters<br/>`kind`: one of `discussions`, `announcements`, `single`, `questions` (default `discussions`)<br/>`closes_at`: text up to undefined characters<br/>`one_each`: yes or no (default `false`)<br/>`answered_announcements`: yes or no (default `false`)<br/>`max_files`: a whole number from 0 to 20 (default `5`)<br/>`max_file_mb`: a whole number from 1 to 500 (default `50`)<br/>`idle_days`: a whole number from 0 to 365 (default `0`)<br/>`limit_messages`: a whole number from 0 to 1000 (default `0`)<br/>`limit_hours`: a whole number from 1 to 720 (default `24`) |

## `activity_label`

A text among the activities of a course.

### Types of activity

| Type | What it is | Kind | Supports | Settings |
| --- | --- | --- | --- | --- |
| `activity_label` | A text among the activities of a course | material | `copy`, `inline` | `content`: text up to 20000 characters |

## `activity_link`

A link to another site.

### Types of activity

| Type | What it is | Kind | Supports | Settings |
| --- | --- | --- | --- | --- |
| `activity_link` | A link to another site | material | `copy` | `address`: text up to 2000 characters<br/>`opens`: one of `new_tab`, `same_tab`, `inside` (default `new_tab`)<br/>`about`: text up to 20000 characters |

## `activity_survey`

Questions to a group of people, with a name or without one.

### Types of activity

| Type | What it is | Kind | Supports | Settings |
| --- | --- | --- | --- | --- |
| `activity_survey` | Questions to a group of people, with a name or without one | activity | `copy`, `exceptions`, `submissions`, `groups` | `about`: text up to 20000 characters<br/>`anonymous`: yes or no (default `true`)<br/>`several`: yes or no (default `false`)<br/>`change`: yes or no (default `true`)<br/>`opens_at`: text up to undefined characters<br/>`closes_at`: text up to undefined characters<br/>`results`: yes or no (default `false`)<br/>`thanks`: text up to 20000 characters |
