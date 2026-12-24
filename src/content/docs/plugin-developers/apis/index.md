---
title: Server APIs
description: The services a plugin uses on the server, how it gets them, and what is not offered yet.
sidebar:
  label: Overview
  order: 0
---

On the server, a plugin works with the **services** of the core modules: Rust types with asynchronous methods. Use a service whenever it exists, and never the tables behind it. The service checks permissions, publishes events and keeps the history; a query of your own would skip all three.

## How you get a service

Everything the server calls in your plugin receives a `ServiceContext`:

| Where | How |
| --- | --- |
| Routes | `context.service::<Courses>()` when the router is built |
| Jobs | `run.services.service::<Courses>()?` |
| Listeners | `run.services.service::<Courses>()?` |
| Rule actions, conditions, file areas, privacy handlers | `run.services`, `check.services`, `read.services` |

```rust
fn remind(run: JobRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        let notify = run.services.service::<Notify>()?;
        // …
        Ok(())
    })
}
```

These services are in the context of every process: `Access`, `Identity`, `Users`, `Settings`, `Customise`, `Files`, `Courses`, `Enrol`, `Activities`, `Records`, `Progress`, `Calendar`, `Notify`, `Privacy`, `Events`, `Tasks`. So are what a service of yours is built with: the `Database`, the `Arc<dyn Clock>` and the `Arc<dyn Cache>`. All are cheap to clone.

## A service of your own

A plugin that keeps data has a service: the only door to its tables. It builds it from the context and adds it, so its routes, its jobs and its handlers find it like any other:

```rust
pub fn register(context: ServiceContext) -> Result<ServiceContext> {
    let bookmarks = Bookmarks::new(
        context.service()?,   // Database
        context.service()?,   // Access
        context.service()?,   // Settings
        context.service()?,   // Events
    );
    Ok(context.with(bookmarks))
}
```

In the descriptor: `services: Some(crate::service::register)`. Kampus calls it once, when each process starts, after its own services. Do nothing there but build: no query, no call to another system. If it fails, the server does not start.

## Who acts

Most methods take an `Actor` first and check what it may do:

| Actor | Who |
| --- | --- |
| `Actor::Principal(id)` | A person or a service account |
| `Actor::Visitor(campus)` | Somebody not signed in |
| `Actor::ViewAs(id, session)` | A person seeing a place [as another role](/plugin-developers/quality/seen-as-another-role/); they can only read |

In a route, the actor is `caller.actor`: pass it on as it comes, without building another from the account. In a job or a listener there is nobody: act for the person the work is about, `Actor::Principal(account)`, when what they may see matters.

Methods without an actor (`Courses::takes_part`, `Records::submit_activity_grade`) are for modules that have already decided. If you call one from a route, the check is **yours**.

## Conventions you will meet everywhere

| Convention | Meaning |
| --- | --- |
| `…_in(&mut conn, …)` | The same method on a connection you hold, usually your transaction. Use it whenever you are inside one ([why](/plugin-developers/apis/database/#connections)) |
| `expected_version: Option<i32>` | The version the caller read. The change is refused if somebody changed it meanwhile |
| `PageRequest`, `Page<T>` | Lists come in pages of 50, up to 200, with an opaque cursor |
| `Result<T>` | `kampus_common::Result`, with an [error](/plugin-developers/apis/errors/) every client understands |

## The guides

| Area | Pages |
| --- | --- |
| Foundations | [Access and permissions](/plugin-developers/apis/access/) · [Settings](/plugin-developers/apis/settings/) · [Database and upgrades](/plugin-developers/apis/database/) · [Errors](/plugin-developers/apis/errors/) · [HTTP routes](/plugin-developers/apis/http/) |
| Working apart | [Events](/plugin-developers/apis/events/) · [Jobs](/plugin-developers/apis/jobs/) · [Notifications](/plugin-developers/apis/notifications/) |
| People and learning | [People and identity](/plugin-developers/apis/people/) · [Courses and groups](/plugin-developers/apis/courses/) · [Enrolment](/plugin-developers/apis/enrolment/) · [Grades](/plugin-developers/apis/grades/) · [Progress](/plugin-developers/apis/progress/) · [Calendar](/plugin-developers/apis/calendar/) |
| Content and look | [Files](/plugin-developers/apis/files/) · [Customisation](/plugin-developers/apis/customisation/) · [Texts on the server](/plugin-developers/apis/texts/) |
| The rest | [Privacy](/plugin-developers/apis/privacy/) · [Time and identifiers](/plugin-developers/apis/time-and-ids/) · [Caching](/plugin-developers/apis/caching/) · [Commands](/plugin-developers/apis/commands/) |

Every public item has its documentation in the code. Build it and open `target/doc/kampus_courses/index.html`, for example:

```bash
docker compose run --rm rust cargo doc --no-deps --workspace --target-dir /work/target
```
