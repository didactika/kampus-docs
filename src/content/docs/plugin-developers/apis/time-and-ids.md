---
title: Time and identifiers
description: Instants, days, time zones, clocks in tests, and typed identifiers.
sidebar:
  order: 19
---

## Instants

An instant is `kampus_common::Timestamp`: UTC, with microseconds, the precision of the database. It travels as RFC 3339 (`2030-03-01T09:00:00Z`).

```rust
let starts = Timestamp::parse_rfc3339("2030-03-01T09:00:00+01:00")?;

query.bind(starts.as_offset_date_time());                              // to the database
let read = Timestamp::from_offset_date_time(row.get("starts_at"));     // from the database
```

In a table it is `Type::Timestamptz`. The linter refuses a column that looks like an instant with another type.

## Days

A birthday, a deadline "on Friday" and a holiday are days, not instants. A day at midnight in UTC is the day before in America. Keep it as `Type::Date`, or do as the calendar does: an entry of whole days with the time zone it belongs to.

In the client, `date(iso)` writes an instant and `day(iso)` its day; `calendarDay(iso)` writes a day kept as midnight in UTC, the same for every reader.

## Whose hour

- **What repeats** ("every Monday at nine") needs the time zone of whoever wrote it, or it moves when the clocks change.
- **What is shown** goes in the language of the reader. The client does it.
- **Schedules of jobs** say their time zone. Use `UTC`, unless the hour matters to people.

## What time is it?

In SQL, use `now()`. It is the clock of the database, the same for every server. In a transaction it does not move, so all its rows have the same moment.

The core modules receive a `Clock`, so that a test can move time with `FixedClock`:

```rust
let clock = Arc::new(FixedClock::new(Timestamp::parse_rfc3339("2030-03-01T09:00:00Z")?));
clock.set(later);
```

If your service takes decisions with the time, accept an `Arc<dyn Clock>` when it is built. A test that waits is a slow test that fails on Fridays.

## Identifiers

```rust
kampus_common::define_id! {
    /// Identifies a bookmark.
    pub struct BookmarkId;
}
```

The macro makes a type around a UUID version 7, which is born ordered by creation:

| | |
| --- | --- |
| `BookmarkId::generate()` | A new one. Make it in the service, before inserting |
| `BookmarkId::from_uuid(row.get("id"))` | From the database |
| `.as_uuid()` | To bind it in a query |
| `"…".parse::<BookmarkId>()` | From text; in a route, use `id(&segment)?` |

Since they are ordered, `order by id desc` gives the newest first, and the last identifier of a page is a good cursor.

Two different types cannot be confused, and the compiler tells you before a test does.

An identifier **is not a secret**. It appears in addresses, logs and exports. That somebody knows it gives them no right: check the permission.

## Identifiers of others

The number of a student in another system, the code of a course in the catalogue of the university: they go in the [external references](/plugin-developers/apis/database/#identifiers-of-other-systems) of the record. `system` says who gave it, and the same identifier may exist in two systems.
