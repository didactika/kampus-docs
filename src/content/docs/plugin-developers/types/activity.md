---
title: Activity types
description: What exists today for plugins that add something people do or read in a course, and what does not.
sidebar:
  order: 8
---

An **activity type** is something a course holds: a page, a file, a quiz, an assignment. A teacher adds a **course module** of a type to a section and gives it a title, its settings, its visibility and its access conditions.

:::caution[Status]
Only the **server contract** exists. The two types of Kampus, a page (`activities.page`) and a file (`activities.file`), are declared in the core. There is no crate for the type, so there is no folder `plugins/` for it. The course editor of the client already lists every declared type and draws its settings, but no page shows an activity to the person who opens it, and there is no extension point to add one. You cannot distribute an activity plugin yet. This page describes the contract as the core uses it, so you can plan for it and comment on it.
:::

## The declaration

A module declares its types in `activity_types`:

```rust
pub const TYPES: &[ActivityTypeDeclaration] = &[ActivityTypeDeclaration {
    code: "activities.page",
    kind: ActivityKind::Material,
    summary: "A page of text",
    features: &["copy"],
    settings: &[ActivitySetting {
        key: "content",
        kind: ValueKind::Text { max: 20_000, default: "" },
    }],
}];
```

| Field | Meaning |
| --- | --- |
| `kind` | `Activity`, something people do, or `Material`, something they read |
| `features` | What it supports: `copy`, `files`, `exceptions`… The core offers only what is listed |
| `settings` | What each course module of the type keeps, checked by its kind |

The core creates, moves, copies, hides, restores and deletes course modules of every type in the same way, and checks their settings. A type that needs tables of its own points to `activities.course_module` with a foreign key and `Cascade`.

## What an activity does with the rest of Kampus

| It wants to… | It calls |
| --- | --- |
| Know whether a person sees a course module | `Activities::visible_to(actor, module)` |
| Know whether they may open it, with its conditions | `Activities::available_module(actor, id, services)` |
| Give grades | `Records::declare_activity_record`, then `Records::submit_activity_grade` ([grades](/plugin-developers/apis/grades/)) |
| Say that a person viewed or submitted | `Progress::notify_view`, `Progress::notify_submission` ([progress](/plugin-developers/apis/progress/)) |
| Know the dates and attempts that apply to a person, with their exceptions | `Activities::effective_values(module, account)` |

## Access conditions

A module can also add a **kind of condition** in `condition_kinds`. Activities keeps the tree of *all*, *any* and *not*; each leaf of your kind lives in a table of yours, with a foreign key to `activities.condition`. You give four functions:

| Function | Does |
| --- | --- |
| `store` | Checks the parameters and keeps the leaf, with the connection it receives. A `validation` error refuses the whole tree |
| `params` | Gives the parameters back to the editor; `None` when what it depended on is gone |
| `met` | Says whether one person meets it. If a row is missing the answer is `false`: a condition must never open by mistake |
| `depending_on` | The leaves that depend on a course module, so that deleting it can warn. Use `nothing_depends` when that never happens |

The kinds of the core show the pattern: `activities.date`, `activities.group` and `activities.profile` in `crates/activities/src/settings/conditions.rs`, and those of `progress` and `records` in the same file of their crates.

:::note[Status]
The server registers the condition kinds and progress rules of any module. The editor of conditions of the client only knows those of the core.
:::

## Rules of progress

`progress_rules` declares something a teacher can require of a type, such as using every attempt. Progress never calls you: when a person meets the rule or stops meeting it, your module says so with `Progress::report_type_rule(module, account, code, met)`.

## Next

[Courses and groups](/plugin-developers/apis/courses/), [grades](/plugin-developers/apis/grades/), [progress](/plugin-developers/apis/progress/).
