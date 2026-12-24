---
title: Performance checklist
description: Keeping a plugin fast with thousands of people, in the queries, the pages and the background.
sidebar:
  order: 4
---

A plugin that is fast with ten courses can stop a campus with ten thousand. These are the mistakes that do not show in development.

## Queries

- [ ] **No query inside a loop.** To show 50 rows with their names, one query brings the rows and one the names: `users.names(&accounts)`.
- [ ] **No permission check for each row.** Ask where the person may once ([lists](/plugin-developers/apis/access/#lists)).
- [ ] **Every list has pages**, with a cursor and a limit. "There will only be a few" stops being true.
- [ ] **Every query that filters or orders has its index**, with the column of the filter first and that of the order after.
- [ ] Only the columns that are used.
- [ ] Totals that are shown a lot and change little are kept, not counted each time.

To look at a query, put data in your test installation and ask PostgreSQL:

```bash
docker compose exec postgres psql -U kampus -c "explain (analyze, buffers) select …"
```

A `Seq Scan` on a table that grows, or many more rows read than returned, is an index that is missing.

## Transactions and connections

- [ ] A transaction only has the changes. What can be read before is read before.
- [ ] Inside it, no other service without its `_in` variant, no call to another system, no file.
- [ ] No lock is held while something slow happens.

## Requests

- [ ] What takes more than a second is a [job](/plugin-developers/apis/jobs/).
- [ ] A call to another system has a limit of time, and its failure does not stop the page.

## Jobs

- [ ] They work in batches and can go on where they stopped.
- [ ] They do not start on the hour, with all the others.
- [ ] With ten times more data they still fit in their `timeout_seconds`.
- [ ] A listener does little, and what is long goes to a job.

## The client

- [ ] What can be drawn on the server is drawn on the server.
- [ ] A widget of a course uses `context.course` and does not ask again.
- [ ] Reads that do not depend on each other go together, with `Promise.all`.
- [ ] Client components are small, and receive only the data they show, not the whole answer.
- [ ] Pictures have their measures, so the page does not jump when they arrive.
- [ ] Nothing asks the API every few seconds. If it must, `usePolling` stops while nobody looks and slows down when it fails.
- [ ] A heavy package is loaded when it is needed, with `lazy`. `npm run budget -w @kampus/web`, after a build, says what each page downloads.

## Memory

- [ ] No file and no table is loaded whole.
- [ ] Nothing grows without a limit in a `static` or in a field of a service.

## Measuring

The server gives its metrics at `/metrics`, with the duration of each route, and the log of each request has its id and its time. Measure before changing: what seems slow is often something else.

See also [monitoring, for operators](/operators/monitoring/) and [caching](/plugin-developers/apis/caching/).
