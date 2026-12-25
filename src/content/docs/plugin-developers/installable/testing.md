---
title: Tests
description: How to test an installable plugin on a campus in memory, as each person, with what the campus would refuse.
sidebar:
  order: 8
---

`kampus plugin test <folder>` builds your plugin, packs it, reads it as a campus does and runs it in the same engine, with its limits and only the capabilities it asks for. The campus around it is in memory. If the tests pass, a campus takes the package.

To run only some, say what their name has: `kampus plugin test widget_reminders -- a_reminder`.

## A test

```rust
use kampus_sdk_tools::{Campus, written};
use serde_json::json;

#[test]
fn nobody_sees_or_ends_the_reminder_of_another() {
    let campus = Campus::here();
    let (ana, luis) = (campus.person("Ana"), campus.person("Luis"));
    campus
        .seat(ana)
        .fill("add", &json!({ "text": "Bring the book" }))
        .unwrap();
    let id = campus.table("reminder")[0]["id"].clone();

    let answer = campus.seat(luis).press("done", &json!({ "id": id })).unwrap();
    assert!(!written(&answer.view.unwrap()).contains("Bring the book"));
    assert!(written(&campus.seat(ana).widget().unwrap()).contains("Bring the book"));
}
```

`Campus::here()` is a new campus with your plugin installed. A **seat** is somebody in front of a page: it says what they see and what they do. `written` turns a view into its text, to look for something in it.

## The campus

| To… | Use |
| --- | --- |
| Have people and courses | `campus.person("Ana")`, `campus.course("Chemistry", &[ana, luis])` |
| Give a permission | `campus.allow(ana, "read")`, `campus.allow_in(course.scope, ana, "read")` |
| Change a setting | `campus.set("kept_days", 7)` |
| Say what the internet answers | `campus.answers("https://api.example.org/forecast?city=1", 200, r#"{…}"#)` |
| Read a table of yours | `campus.table("reminder")` |
| Delete somebody | `campus.forget(ana)` |
| Tell of an event | `campus.happens(…)` |
| Run a job | `campus.run("forget", &payload)` |
| See what it published and left for later | `campus.inside().published`, `campus.inside().enqueued` |

## The seat

| To… | A widget | A page |
| --- | --- | --- |
| See it | `seat.widget()` | `seat.page("all?page=2")` |
| Press a button | `seat.press("done", &input)` | `seat.press_on("all", "turn", &json!(2))` |
| Send a form | `seat.fill("add", &values)` | `seat.fill_on("index", "leave", &values)` |

`campus.visitor()` is somebody who has not signed in. `seat.reading("es")` reads in another language, `seat.at(course.scope)` is in a course, and `seat.with("shown", 1)` changes a setting of the widget there.

What the plugin or the campus refuses is an error with its `kind`, its `code` and its `fields`. If the plugin breaks or goes over a limit, the test fails saying where.

## What to test

- What each action does, and what it says when something is wrong.
- That **a person never sees or changes what belongs to another**. Do what the page would not let them: press a button with the identifier of somebody else.
- What a visitor and somebody without the permission find.
- A job and an event twice.
- That what a deleted account leaves is shown well.
- Nothing, one, and more than fit in a page.

## What the tests do not tell

The campus in memory is not the database: it orders texts in another way. It does not draw either. Before you publish, install the plugin on a campus of your own and look at it.

## Next

- [Sign it and publish it](/plugin-developers/installable/publishing/)
