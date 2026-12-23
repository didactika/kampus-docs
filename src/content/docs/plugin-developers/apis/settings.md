---
title: Settings
description: Declaring what a campus, a course or a person can configure, and reading the value that applies.
sidebar:
  order: 2
---

A **setting** is a value that somebody can change in a scope: the platform, a campus, a category, a course, a section or an activity. You declare it; Kampus draws its page in the administration, keeps its history, checks its type and works out which value applies where.

## Declaring

```rust
pub const LIMIT: &str = "widget_bookmarks.limit";

pub const SETTINGS: &[SettingDeclaration] = &[SettingDeclaration {
    key: LIMIT,
    summary: "How many bookmarks a person may keep",
    group: "general",
    kind: ValueKind::Integer { min: 1, max: 1000, default: 100 },
    levels: &[ScopeKind::Platform, ScopeKind::Campus],
    permission: CONFIGURE,
    restart_required: false,
}];
```

| Field | Meaning |
| --- | --- |
| `key` | `<component>.<name>`. If it counts a time, end it in `_days`, `_hours`, `_minutes` or `_seconds`: the administration then writes the unit |
| `summary` | What it sets, in English; shown when no text names it |
| `group` | Its section in the page of the component |
| `kind` | `Boolean`, `Choice`, `Integer`, `Text`, `RichText` or `Plugin`, with its limits and its default |
| `levels` | The kinds of scope where it can be set |
| `permission` | The permission that changes it, one of yours |
| `restart_required` | Whether the server applies it only when it starts |

Choose a **default that works**: a plugin should be useful without opening its settings.

Its texts, in `strings/`:

| Key | What it is |
| --- | --- |
| `widget_bookmarks.limit` | Its name |
| `widget_bookmarks.limit.hint` | The help under the name, optional |
| `widget_bookmarks.mode.compact` | The name of the option `compact` of the setting `mode` |
| `widget_bookmarks.group.general` | The title of the group; "General" without it |

:::note[Status]
The name of a component in the administration comes from the texts of the client (`admin.module.<name>`), which a plugin cannot add. The page of the settings of a plugin shows that key as its title until this changes.
:::

## Reading

```rust
let limit = settings.resolve(LIMIT, campus).await?.value.as_i64().unwrap_or_default();
```

Always give the scope **where the thing happens**: the course for something in a course. `resolve` walks up from there, and the value of the nearest scope that set one wins, unless one above **locked** its own. When nobody set it, you get the default. `origin` says where the value came from.

| Method | Use |
| --- | --- |
| `resolve(key, scope)` | One setting |
| `resolve_prefix("widget_bookmarks.", scope)` | All of yours, in one query |
| `resolve_prefix_in(&mut conn, …)` | The same inside a transaction |

Read settings when you need them; do not keep their values in the service. A change applies at the next read.

## Preferences of a person

A **preference** is a value each person chooses for themselves. Declare it in `preferences`:

```rust
pub const PREFERENCES: &[PreferenceDeclaration] = &[PreferenceDeclaration {
    key: "widget_bookmarks.newest_first",
    summary: "Whether the newest links come first",
    kind: ValueKind::Boolean { default: true },
}];
```

`Users` keeps them, and the API gives them at `/api/v1/users/me/preferences`.

## A setting, a preference or a widget setting?

| Who decides | Use |
| --- | --- |
| Whoever runs the campus or the course, for everybody there | A setting |
| Each person, for themselves everywhere | A preference |
| Whoever places a widget, for that placement | A [setting of the widget](/plugin-developers/types/widget/#settings) |

The operator configures the infrastructure (addresses, keys, passwords) in the configuration of the server, **never** in a setting: settings can be read in the administration and are kept in their history.

## Reacting to a change

Every change publishes `settings.changed`. [Listen to it](/plugin-developers/apis/events/) only if a change has to do something at once.

## See also

[Every setting](/reference/settings/) · [Changing settings, for administrators](/administrators/settings-and-activity/)
