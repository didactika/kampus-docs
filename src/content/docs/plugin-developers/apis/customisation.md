---
title: Customisation
description: Letting a campus rename your words, turn features off, add fields, arrange pages and write rules.
sidebar:
  order: 16
---

`Customise` keeps what a campus changes without code. Your plugin can **use** it (call things as the campus calls them, respect what is turned off) and **offer** more (its own words, features and actions). Everything works like settings: the nearest scope wins, unless one above locks it.

## Words

A campus may call its courses "subjects". On the server, ask for the word instead of writing it:

```rust
let word = customise.term("courses.course", scope, "en").await?;
```

Declare a term only for the nouns of your plugin that a campus may want to call otherwise:

```rust
pub const TERMS: &[TermDeclaration] = &[TermDeclaration {
    code: "widget_mentoring.session",
    forms: &[
        TermForms { language: "en", singular: "session", plural: "sessions", gender: None },
        TermForms { language: "es", singular: "sesión", plural: "sesiones", gender: Some(Gender::Feminine) },
    ],
}];
```

The first language is used for those you do not write. `gender` is for the languages where the words around it agree with it, such as Spanish or German; it is `None` in the others.

In the client, a text [names the term](/plugin-developers/client/translation/#the-words-of-the-campus) and people read the word of their campus.

## Features

A **flag** is a part of your plugin that a scope can turn off:

```rust
pub const FLAGS: &[FlagDeclaration] = &[FlagDeclaration {
    code: "widget_mentoring.requests",
    summary: "Learners may ask for a session",
    default: true,
}];
```

```rust
customise.require_flag("widget_mentoring.requests", course.scope).await?;
```

`require_flag` answers `conflict`, `customise.feature_off`. Turning a feature off hides it and **keeps its data**.

A flag or a setting? A flag turns a whole feature on or off, and appears with those of the rest of Kampus. A [setting](/plugin-developers/apis/settings/) adjusts how something works.

## Actions for rules

A campus writes rules: *when somebody enrols, add them to this group*. Your plugin can offer **actions**:

```rust
pub const RULE_ACTIONS: &[RuleActionDeclaration] = &[RuleActionDeclaration {
    code: "widget_bookmarks.keep_for",
    summary: "Keeps a link for the account of the event",
    params: &[RuleParameter {
        key: "url",
        kind: ValueKind::Text { max: 2000, default: "" },
        required: true,
    }],
    needs: &["account"],
    permission: CONFIGURE,
    publishes: &[BOOKMARK_ADDED],
    run: keep_for,
}];
```

| Field | Meaning |
| --- | --- |
| `params` | What whoever writes the rule fills in |
| `needs` | The fields the event must have. The action is offered only for events that have them |
| `permission` | What the owner of the rule must hold where the event happens. A rule never lets anyone do more than they could |
| `publishes` | The events it may cause. A rule that runs it cannot start from them, so it never feeds itself |
| `run` | Receives the `event`, the `params` already checked, the `owner` and the services |

Whoever writes a rule reads the action and its parameters in their language, from the `web/strings` of your plugin: `<action>.action`, `<action>.<param>` and, for the options of a choice, `<action>.<param>.<option>`.

```json
{
  "widget_bookmarks.keep_for.action": "Keep a link for the person",
  "widget_bookmarks.keep_for.url": "Address"
}
```

Like a listener, it may run twice for the same event, and does nothing the second time. When it publishes, pass the event as the cause.

Your events are also triggers for rules, named by `<event>.event` in the same strings (`"widget_bookmarks.bookmark_added.event": "A bookmark was kept"`), or by their `summary` without it. There is nothing else to do: the more your event says in its `fields`, the more a rule can compare.

## Custom fields

A campus adds fields to courses, such as credits or level. If your plugin has a kind of record that deserves them, declare it in `field_kinds`, keep a table that links your record with `customise.field_value`, and write the values with `write_value_in` inside your transaction. `courses` is the example to follow.

To **read** the fields of a course, use `Courses::course_fields(actor, course)`, which leaves out the private ones the reader may not see.

## Pages and menus

`page_kinds` and `menu_kinds` declare pages arranged with widgets and menus. They are for modules that show pages of their own, which plugins cannot do yet. A plugin goes on the pages of the core with a [widget](/plugin-developers/types/widget/).

## The look

The theme of a scope (colours, type, corners, density) reaches your client half by itself when you use the design system: see [themes](/plugin-developers/client/theming/).

## See also

[Features and terms](/reference/features-and-terms/) · [Customisation, for administrators](/administrators/customisation/)
