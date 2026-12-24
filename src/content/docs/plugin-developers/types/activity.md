---
title: Activity types
description: The contract of a type of activity, something people do or read in a course, from its declaration to its page.
sidebar:
  order: 3
---

An **activity type** is something a course holds: a poll, a quiz, an assignment, a page to read. A teacher adds a **course module** of the type to a section and gives it a title, its settings, its visibility and its access conditions. The person who opens it gets a page of its own.

Kampus brings two materials, a page of text (`activities.page`) and a file (`activities.file`). Every other type is a plugin of this kind, in `crates/activity/plugins/<name>`. The tutorial [an activity](/plugin-developers/tutorials/activity/) builds one from the first file to the votes of a class.

## Who does what

| Kampus | Your plugin |
| --- | --- |
| Creates, moves, copies, hides, restores and deletes the course modules, with their title and place | Says which settings each one keeps |
| Lists the type in the course editor, and draws a field per setting | Gives the name, the icon and the texts of the settings |
| Gives the page: the way back, the title, the dates and limits, what a person still needs to enter, the completion, the previous and the next | Draws what is inside: its **view** |
| Notes that the page was opened, and keeps the progress | Says when a person submitted, or met a rule of its own |
| Keeps the grade book and the calendar | Sends the grades |

So a type that only shows something, such as a video of a service or a drawing, is a declaration and a view. One that keeps what people do adds tables, a service and routes.

## The declaration

A plugin declares **one** type, with the name of the plugin as its code:

```rust
pub const ACTIVITY_TYPES: &[ActivityTypeDeclaration] = &[ActivityTypeDeclaration {
    code: "activity_poll",
    kind: ActivityKind::Activity,
    summary: "A question with options, each person votes once",
    icon: "activity_poll.ballot",
    features: &["copy"],
    settings: &[ActivitySetting {
        key: "question",
        kind: ValueKind::Text { max: 200, default: "" },
    }],
}];
```

| Field | Meaning |
| --- | --- |
| `code` | The name of the plugin |
| `kind` | `Activity`, something people do, or `Material`, something they read |
| `summary` | What it is, in English, for the reference and the operator |
| `icon` | An [icon](/reference/icons/) of the client, or `<plugin>.<icon>` for [one you bring](/plugin-developers/client/icons/#an-icon-of-your-own) |
| `features` | What it supports: `copy`, `files`, `exceptions`… Kampus offers only what is listed |
| `settings` | What each course module of the type keeps, checked by its kind |

### Settings

The kinds are those of every [setting](/plugin-developers/apis/settings/). Three things are particular to activities:

- A `Text` of more than 200 characters is written in several lines, and a shorter one on one.
- `ValueKind::RichText { max }` keeps text with format. The teacher writes it in the editor of Kampus, and the server cleans it before it is kept. Show it with `RichText` of the host.
- The names `opens_at`, `due_at`, `cutoff_at` and `closes_at` mean what they say to the rest of Kampus: the calendar shows them, a teacher can give a person or a group [others](/plugin-developers/apis/courses/), and the page tells each person their own.

The texts are in `web/strings`: `activity_poll.name` is what a teacher picks, `activity_poll.about` explains it, and each setting has `activity_poll.setting.<key>` and, when it needs one, `activity_poll.setting.<key>.hint`.

## The page of an activity

Every activity is at `/courses/{course}/activities/{module}`. The content of the course links there. The page shows, from top to bottom:

1. The way back to the course, and the title with the icon and the name of the type.
2. The state of the person, and the dates and limits **as they apply to them**, with their exceptions.
3. Your view.
4. The previous and the next activity, among those the person may open.

You get the rest without writing it:

- Whoever may not see the activity finds no page.
- Whoever sees it and may not enter yet reads what is missing, condition by condition. **Your view is not rendered**, and the API keeps the settings from them.
- Opening the page counts as a view, and completes the activity when the teacher asked for that.
- If your view fails, the page says so in its place and the rest stays.

## The view

The package of the client half exports `activity`:

```ts
import type { ActivityPlugin } from "@kampus/web/host";

import { PollView } from "./PollView";

export const activity: ActivityPlugin = { code: "activity_poll", render: PollView };
```

The build of the client finds the folder and writes the registry; there is no list to edit. `render` is a server component and receives:

| Prop | What it is |
| --- | --- |
| `course` | The course |
| `module` | The course module: its `id`, title, dates and the rest |
| `settings` | What it keeps, by key |
| `state` | How far the person is, or `null` when nothing is known |
| `language` | The language of the reader |

What answers a click is a client component inside it, which asks the routes of your plugin. Draw no title: the page has it.

## What people do

An activity tells the rest of Kampus what happens in it. Your service calls:

| When | It calls |
| --- | --- |
| Anybody reads or changes anything of a course module | `Activities::available_module(actor, id, services)`. It answers `not_found` to whoever does not see it. Then check `available`: `false` means that they may not enter yet |
| A person submitted | `Progress::notify_submission(module, account)` ([progress](/plugin-developers/apis/progress/)) |
| A person has a grade | `Records::declare_activity_record`, then `Records::submit_activity_grade` ([grades](/plugin-developers/apis/grades/)) |
| It needs the dates and attempts that apply to a person | `Activities::effective_values(module, account)` |

:::caution
Your routes are public like any other. The page hides your view from whoever may not enter, but nothing stops them from calling your API, so **every** route starts with `available_module`. A test of the tutorial proves it: *nobody votes where they may not enter yet*.
:::

A table of yours that belongs to a course module points to `activities.course_module` with a foreign key and `Cascade`. Copying a course module copies its settings, and nothing of what people did.

## Rules of progress

A teacher can always ask that a person opens an activity, submits it or gets a grade. `progress_rules` adds what is particular to your type, such as using every attempt. Progress never calls you: when a person meets the rule, or stops meeting it, your service says so with `Progress::report_type_rule(module, account, code, met)`.

## Access conditions

A plugin can also add a **kind of condition** in `condition_kinds`, something a teacher requires before a person enters. Kampus keeps the tree of *all*, *any* and *not*; each leaf of your kind is a row of a table of yours, with a foreign key to `activities.condition`. You give four functions:

| Function | Does |
| --- | --- |
| `store` | Checks the parameters and keeps the leaf, with the connection it receives. A `validation` error refuses the whole tree |
| `params` | Gives the parameters back to the editor; `None` when what it depended on is gone |
| `met` | Says which of **several** leaves a person meets. A page asks for all its activities at once, so answer with one query. A leaf you leave out is broken, and never opens anything |
| `depending_on` | The leaves that depend on a course module, so that deleting it can warn. Use `nothing_depends` when that never happens |

The text `<kind>.condition` tells people what they need, filled in with the parameters of the leaf. The kinds of the core show the pattern: `crates/activities/src/settings/conditions.rs`, and the same file of `progress` and `records`.

:::note[Status]
The server accepts the kinds of any plugin, and the page of an activity explains them. The editor of conditions of the client only offers those of the core, so today a condition of yours is set through the API.
:::

## The rules of the type

`kampus_activity::conformance::problems` checks them in your tests, and the server again when it starts:

- the plugin declares one type, whose code is its name, with a summary and an icon;
- no two settings share a key;
- its rules of progress are of its own type;
- it declares no widget and no outline.

## Checklist

- [ ] Every route starts by asking for the course module as the caller sees it.
- [ ] [Seen as a learner](/plugin-developers/quality/seen-as-another-role/) it shows what a learner sees, and nobody's answers.
- [ ] The view reads well with nothing in it yet, for whoever teaches and for whoever learns.
- [ ] It works in light and in dark, on a narrow window and with the keyboard.
- [ ] What people do in it is exported and erased by a [privacy handler](/plugin-developers/apis/privacy/).
- [ ] Changing a setting after people took part breaks nothing. In the poll, the vote keeps the words of its option.
- [ ] The texts are in every language you support, with the name, the explanation and a label per setting.

## Next

[Build one](/plugin-developers/tutorials/activity/) · [Courses and groups](/plugin-developers/apis/courses/) · [Grades](/plugin-developers/apis/grades/) · [Progress](/plugin-developers/apis/progress/)
