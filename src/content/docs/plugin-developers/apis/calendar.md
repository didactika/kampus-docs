---
title: Calendar
description: Adding entries for a course, a campus or a person, and reading what each one sees.
sidebar:
  order: 14
---

`Calendar` holds the entries people make, and shows beside them the dates of the activities and the events of other calendars. The dates of activities are never copied: they are read each time, with the exceptions of the person who looks.

## Reading

| Method | Gives |
| --- | --- |
| `agenda(actor, from, to)` | Everything the person sees in a window: their own, and the calendars they follow |
| `course_calendar(actor, course, from, to)` | The calendar of a course |
| `entries_for(actor, scope, from, to)` | The entries of one scope, or the personal ones without it |

A window is at most a year. Each `Item` has its `kind`, `title`, `starts_at`, `ends_at`, `all_day`, and the entry, the activity or the occurrence it comes from. Entries that repeat come as one item for each time.

In a widget, ask the API: the [agenda of the tutorial](/plugin-developers/tutorials/widget/) uses `GET /calendar/agenda`.

## Adding entries

```rust
let entry = calendar
    .create_entry(
        &actor,
        Some(course.scope),
        EntryFields {
            title: "Laboratory visit".to_owned(),
            description: None,
            starts_at,
            ends_at,
            time_zone: Some("Europe/Madrid".to_owned()),
            all_day: false,
            recurrence: Some("FREQ=WEEKLY;COUNT=4".to_owned()),
            group: None,
        },
    )
    .await?;
```

With a scope, everybody who sees its calendar sees the entry, and the actor needs `calendar.manage` there. With `None` it is personal, and nobody else sees it, not even an administrator.

Give `time_zone` to an entry that repeats: "every Monday at nine" stays at nine when the clocks change only if Kampus knows whose nine it is.

Keep the identifier of what you create. `update_entry` and `delete_entry` change it, and `change_occurrence` moves or cancels one time of those that repeat.

## Dates of your own things

If something of your plugin has a date, think twice before copying it to the calendar: from then on it has to be corrected in two places. An entry made and deleted together with its record, by the same service, works. There is no way yet for a plugin to give its dates to the calendar as activities do.

## Events

`calendar.entry_created`, `calendar.entry_updated`, `calendar.entry_deleted`, with the `entry`.

## See also

[Operations of the calendar](/reference/http-api/#calendar) · [Calendar, for learners](/learners/calendar/) · [Time and identifiers](/plugin-developers/apis/time-and-ids/)
