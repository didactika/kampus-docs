---
title: The manifest
description: Every part of kampus-plugin.toml, the capabilities and their risk, the tables, the texts and the icon.
sidebar:
  order: 5
---

`kampus-plugin.toml` tells the campus everything about a plugin before any of its code runs. What it does not declare does not exist, and a word it does not know is an error.

## Who it is

```toml
[plugin]
id = "org.example.reminders"
type = "widget"
name = "reminders"
version = "0.1.0"
publisher = "org.example"
sdk = "^1.0"
license = "AGPL-3.0-or-later"
summary = "The reminders each person writes for themselves."
homepage = "https://www.example.org/reminders"
```

| Field | What it is |
| --- | --- |
| `id` | Its identifier, a domain of yours written backwards. **It never changes**: it is how a campus knows that a package is a version of a plugin it has |
| `type` | `widget` or `local` |
| `name` | Its name among those of its type: lower-case letters, digits and `_`, 32 at most. With the type before it, `widget_reminders`, it is its name in the campus |
| `version` | [Semantic](https://semver.org). A campus takes only a newer one |
| `publisher` | Who signs it, as the campus knows your key |
| `sdk` | The versions of the [interfaces](/reference/plugin-interfaces/) it works with. `^1.0` is any version 1 |
| `license` | Its licence, as an SPDX expression |
| `summary` | What it does, in one sentence in English. People read the text `about` instead |
| `homepage` | Where to read about it. Optional |

## Capabilities

What a plugin asks for, each with its reason. An administrator reads them in this order of risk, and accepts all or nothing.

```toml
[capabilities]
storage = "Keeps the suggestions."
"read:people" = "Shows who left each one."
"http:api.example.org" = "Sends each suggestion to the panel of the school."
```

| Capability | Opens | Risk |
| --- | --- | --- |
| `http:<host>` | HTTPS requests to that host | High |
| `read:people` | The names of people, as whoever looks sees them | High |
| `read:courses` | Courses, as whoever looks sees them | Medium |
| `files` | Files of its own | Medium |
| `listen` | Learning of the events it lists | Medium |
| `storage` | Its own tables | Low |
| `events` | Publishing its own events | Low |
| `jobs` | Its jobs | Low |

Who is calling, permissions, settings, texts and the log need none.

- **Write the reason for a person.** "Shows who left each one" helps to decide; "needed by the plugin" does not.
- Ask only for what you use. In a new version, what you add stops it until an administrator accepts again.
- A host is written whole. There is no `*`, no address in numbers and no name of an inner network.

## What it adds

Everything is named without the name of the plugin. The campus puts it before: the permission `read` of `local_suggestions` is `local_suggestions.read`.

### Permissions

```toml
[[permissions]]
name = "read"
kind = "read"
risks = ["personal_data"]
lowest = "campus"
roles = ["campus_administrator", "manager"]
```

| Field | Values |
| --- | --- |
| `kind` | `read` or `write` |
| `risks` | `personal_data`, `configuration`, `script_injection`, `data_loss`, `trust_escalation`, `spam` |
| `lowest` | The lowest place where it means something: `campus`, `category`, `course`, `section`, `activity`… |
| `roles` | Who has it from the start: the code of the [roles](/reference/permissions/) of a new campus, such as `manager`, `teacher` or `learner` |

### Settings

```toml
[[settings]]
name = "kept_days"
type = "integer"
min = 1
max = 30
default = 30
```

| `type` | Its own fields |
| --- | --- |
| `boolean` | `default` |
| `choice` | `options`, `default` |
| `integer` | `min`, `max`, `default` |
| `text` | `max`, `default` |
| `rich_text` | `max` |

`levels` says where it can be set, `["campus"]` without it; and `permission`, which permission of yours sets it. Without one, it is set by whoever manages the plugins.

### Events, listeners and jobs

```toml
[[events]]
name = "suggestion_left"
summary = "Somebody left a suggestion."
fields = ["suggestion"]

[[listeners]]
event = "courses.course_created"

[[jobs]]
name = "forget"
summary = "Deletes a suggestion whose days are over."
attempts = 5
backoff_seconds = 30
schedule = "0 3 * * *"
```

- In an event, `fields` are those of its payload; `personal`, the ones among them with personal data; and `audited = true` writes each one in the activity log.
- The events a plugin can listen to are in [the reference](/reference/events/). They are named one by one: nobody listens to everything.
- A job without `schedule` runs when the plugin asks for it. `attempts` and `backoff_seconds` have the values above without saying them. The wait doubles each time.

### Pages

Only for a local plugin:

```toml
[[pages]]
name = "index"

[[pages]]
name = "all"
permission = "read"
```

### The widget

Only for a widget:

```toml
[widget]
single = true

[[widget.sizes]]
page = "customise.dashboard"
min = [3, 4]
default = [4, 4]
max = [12, 4]
resize = "horizontal"
grows = true

[[widget.settings]]
name = "shown"
type = "integer"
min = 1
max = 50
default = 10
```

| Field | What it is |
| --- | --- |
| `single` | A page holds it once at most |
| `page` | A [kind of page](/reference/pages-and-widgets/): `customise.dashboard` is the home of a person, `courses.course` the page of a course |
| `min`, `default`, `max` | Columns and rows: up to 12 and 24 |
| `resize` | `none`, `horizontal`, `vertical` or `both`. The sizes change only in that direction |
| `grows` | It is as tall as its content. Then `resize` is `horizontal` or `none`, and the three sizes have the same rows |

The settings of a widget are of the same types. `required` and `translatable` are for texts: the second is written in each language, and your plugin receives that of the person.

## Tables

```toml
[[migrations]]
name = "the reminders"

[[migrations.tables]]
name = "reminder"
key = ["id"]
indexes = [["account", "created_at"]]
columns = [
    { name = "id", type = "uuid" },
    { name = "account", type = "account" },
    { name = "text", type = "text", max = 200 },
    { name = "created_at", type = "timestamp" },
]
```

| Type | What it holds |
| --- | --- |
| `uuid` | An identifier. With `references = "<table>"`, that of a row of another table of yours, and it goes with it |
| `text` | A text: 255 characters, or up to 50 000 with `max`. `options` lists the only ones it takes |
| `integer`, `decimal`, `boolean` | A whole number; one with four decimals; yes or no |
| `date`, `timestamp` | A day; an instant |
| `json` | A document of 64 KiB at most |
| `account` | A person. **Personal data**: see below |
| `course`, `course_module`, `scope` | Something of the campus. The row goes when it does |

A column is needed unless it says `optional = true` or has a `default`. `key` tells one row from another, `unique` are other columns that no two rows share, and `indexes` those your rows are found or ordered by.

### Changing them

Each `[[migrations]]` is a step. Add a new one for each change, and **never touch one that was published**: a campus that has already run it refuses the package.

A step adds tables, columns (`[[migrations.columns]]`) and indexes (`[[migrations.indexes]]`). None takes away, so a version that goes wrong never loses what people wrote.

### Personal data

What is in a row with an `account` belongs to that person. When they ask for their data, the campus gives it to them, and when their account is deleted, it deletes the row. If the column is `optional`, the row stays without them. You write nothing for that. If a row has something about a person, put their account in it.

## Texts

`strings/<language>.json`, one file for each language. English is needed, with the name of the plugin. Each key starts with the name of the plugin in the campus:

| Key | Where it is read |
| --- | --- |
| `widget_reminders.name` | The name of the plugin, everywhere |
| `widget_reminders.about` | What it does, in one sentence |
| `widget_reminders.setting.shown` | The name of a setting. With `.hint`, its help |
| `widget_reminders.choice.<setting>.<option>` | An option of a `choice` |
| `local_suggestions.read.permission` | What a permission lets do |
| `local_suggestions.suggestion_left.event` | What an event tells |
| `local_suggestions.forget.job` | What a job does |
| `local_suggestions.page.all` | The name of a page |

The rest are yours, and you read them with `text("none")`. A text with `{name}` gets its value from `text_with("left", &[("name", &name)])`.

A campus calls things in its own way: a course may be a *subject*. Do not write those words; ask for them with `term("courses.course")`. They are in [the reference](/reference/features-and-terms/).

## The icon

`icons/plugin.svg` is the icon of the plugin. It is drawn in one colour, that of the theme, so only its box and its paths are read: no colours, no groups, no gradients. [Material Symbols](https://fonts.google.com/icons) have that form, and they are the icons of the rest of the campus.

## Next

- [Views](/plugin-developers/installable/views/)
- [What a plugin may ask of the campus](/plugin-developers/installable/campus/)
