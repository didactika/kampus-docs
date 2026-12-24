---
title: What a plugin may ask of the campus
description: Who is calling, permissions, settings, data, events, jobs, files, courses, people and the internet, with examples.
sidebar:
  label: Asking the campus
  order: 7
---

Your plugin reaches the campus only through these functions. Each one answers what **the person it works for** would see: what they may not see is as if it was not there. The [reference](/reference/plugin-interfaces/) has every field.

## Who, where and when

```rust
let caller = caller();          // the account, the language, the time zone, the instant…
let me = signed_in()?;          // the account, or an error for a visitor
let here = scope()?;            // the campus, the course or the activity of the call
let id = new_id();              // a new identifier, ordered by time
```

`caller().now` is the instant of the call. There is no other clock, and there are no random numbers but those of `new_id`.

## Permissions

```rust
if may("local_suggestions.read") { … }
```

It takes one of yours, or one [of the campus](/reference/permissions/), written whole. In a job and in an event nobody has any.

## Settings and texts

```rust
let days: u32 = setting("kept_days")?;
let title = text("page.all");
let left = text_with("left", &[("count", &total)]);
let course = term("courses.course");
```

`setting` answers the value that applies where the call is: a course may have another than its campus.

## Your tables

```rust
use kampus_sdk::storage::{self, Comparison};

let late: Vec<Loan> = storage::rows("loan")
    .eq("account", me)
    .only("due_on", Comparison::Lt, today)
    .ascending("due_on")
    .page(50, 0)
    .read()?;
```

| To… | Use |
| --- | --- |
| Read | `.read()`, `.first()`, `.count()` |
| Choose rows | `.eq(…)`, `.one_of(…)`, `.only(column, comparison, value)` |
| Add a row; add it or change the one with its key | `storage::insert(table, &row)`, `storage::put(table, &row)` |
| Change or delete the rows chosen | `.update(&json!({ … }))`, `.delete()` |
| Make the changes, all or none | `storage::apply([ … ])` |

- **Read once, not once for each row.** Ask for the rows of all the things you show with `one_of`. A page may ask the campus 200 times, and each time takes a while.
- A row is a structure with a field for each column. What is `optional` in the table is an `Option`.
- An update and a delete need at least one condition, so nobody empties a table by mistake.
- One read gives 500 rows at most, and one `apply` takes 500 changes.

There is no SQL, and there are no tables of others.

## Events

You publish yours in the list of changes, so they are told only if the changes stay:

```rust
storage::apply([
    storage::insert("suggestion", &left)?,
    storage::publish("suggestion_left", Some(&left.id), &json!({ "suggestion": left.id }))?,
])?;
```

To learn of those of the campus, list them in the manifest and write `happened`:

```rust
impl Plugin for Welcome {
    fn happened(event: &Happened) -> Result<()> {
        let greeting = json!({ "id": event.id, "course": event.object, "at": event.at });
        storage::apply([storage::put("greeting", &greeting)?]).map(drop)
    }
}
```

An event may be told twice, and out of order. Here its own identifier is the key of the row, and `put` leaves one. If you answer a problem, it is told again later; `Problem::not_found` says that there is nothing left to do.

## Jobs

`storage::enqueue(name, &payload, seconds)` leaves work for later, in the same list of changes, and `run` does it. A job may run twice too. Give it identifiers and nothing personal: what it carries is seen by whoever operates the campus.

Use one for what is slow. A page has 5 seconds, and a job 60.

## Files

```rust
use kampus_sdk::files;

let file = files::write("chart.png", &bytes)?;
let image = Image::new(file.id, text("chart"));
```

Files belong to the place of the call: those written in a course are found in that course. They are scanned like any other, count in the space of the campus, and have 1 MiB each at most.

## Courses and people

```rust
use kampus_sdk::{courses, people};

let mine = courses::mine(None)?;
let names = people::names(&accounts)?;
let class = people::of_course(&course.id, None)?;
```

Keep the account in your tables, and never the name: a name changes, and when the person leaves it must go. `names` leaves out those the person may not see, so be ready for one that is missing.

Lists come in parts of 100 courses or 200 people. For the next part, give the last one you received.

## The internet

```rust
use kampus_sdk::http;

let forecast: Forecast = http::get("https://api.example.org/forecast?city=1").send()?.document()?;
```

- Only `https`, only hosts of your manifest, and never the inner network of the campus. A redirect is answered as it comes, and not followed.
- While rendering, only `GET`. A page asks 5 times at most, and all of it has to fit in its 5 seconds, which the person waits. It is better to ask in a job, keep the answer in a table and show that.
- Do not write a secret in the plugin: whoever has the package can read it. Ask for it in a setting of the campus.

## The log

```rust
log::warn("the panel did not answer");
```

It goes to the log of the server, with your plugin and the request. Nothing personal is written there.

## Next

- [Tests](/plugin-developers/installable/testing/)
- [Limits and failures](/plugin-developers/installable/limits/)
