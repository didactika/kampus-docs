---
title: Architecture
description: The modules of Kampus, their levels and the rules the build enforces.
sidebar:
  order: 4
---

## Modules

One crate per module, in a strict order: a module depends only on modules **before it** in this list, and hears about the ones after it through events.

| Level | Crates |
| --- | --- |
| 0 Foundation | `kampus-macros`, `kampus-common`, `kampus-db`, `kampus-module` |
| 0 Plugin types | `kampus-widget`, `kampus-outline`, `kampus-activity`, `kampus-local` |
| 0 Ports | `kampus-storage`, `kampus-cache`, `kampus-scan`, `kampus-mail`, `kampus-push` |
| 0 Foundation services | `kampus-events`, `kampus-tasks` |
| 1 Platform | `kampus-access`, `kampus-settings`, `kampus-identity` |
| 2 People | `kampus-files`, `kampus-customise`, `kampus-users` |
| 3 Learning | `kampus-courses` |
| 4 Learning | `kampus-enrol`, `kampus-activities` |
| 5 Learning | `kampus-records`, `kampus-progress` |
| 6 Services | `kampus-notify`, `kampus-calendar`, `kampus-privacy` |
| Plugins | `kampus-widget-…`, `kampus-outline-…`, `kampus-activity-…`, `kampus-local-…` |
| Binary | `kampus-server` |

:::note[Status]
The design also has `kampus-i18n` (the texts of the server), `kampus-api` and `kampus-plugin-host` (plugins as packages). They are not built: today the texts live in the client, and the server composes the API.
:::

## Rules the build enforces

1. A crate depends only on crates listed before it; Cargo forbids cycles and the repository check enforces the order.
2. A module never reads or writes another module's tables. A foreign key points only to its own module or to an earlier one; the documentation check enforces it on the data models.
3. Upward communication is by events, written to an outbox in the same transaction and dispatched after commit.
4. Contributions (permissions, settings, events, jobs, privacy handlers, routes, UI modules, help topics) are declared by each module and collected at start-up.
5. Infrastructure adapters are sub-plugins of their port (`crates/cache/adapters/redis`, …); modules depend only on the ports, and only `kampus-server` registers adapters.
6. A plugin depends on core modules and on the crate of its type, never on another plugin; only `kampus-server` depends on plugins.
7. No service asks another while it holds a connection of the pool.

## Data

Every module owns one PostgreSQL schema, named after it and prefixed per installation (`kmp_` by default): `courses.group` is `kmp_courses.group`. The database enforces integrity with real foreign keys, typed columns and natural keys.

## Infrastructure ports

Every piece of infrastructure is a port, a Rust trait in a foundation crate, with adapters in their own crates. Modules depend only on the port; only `kampus-server` chooses an adapter, from the configuration. The contract of each is in the [plugin types](/plugin-developers/types/#adapters).

| Port | Crate | Adapters today |
| --- | --- | --- |
| Database | `kampus-db` | PostgreSQL |
| File storage | `kampus-storage` (`crates/storage`) | `adapters/opendal`: local disk (`file://`) and any S3-compatible bucket (`s3://`) |
| Cache | `kampus-cache` (`crates/cache`) | `adapters/moka` (`memory://`, in-process), `adapters/redis` (`redis://`, `valkey://`), and `Layered` to put the first in front of the second |
| Mail | `kampus-mail` (`crates/mail`) | `adapters/smtp` (`smtp://`, `smtps://`) |
| Push | `kampus-push` (`crates/push`) | `adapters/webpush` (`webpush://`) |
| Malware scanning | `kampus-scan` (`crates/scan`) | `adapters/clamd` (`clamd://`) |

Each port has a **conformance suite** (the `conformance` feature of the port crate). An adapter is supported only when it passes it against a real backend, in CI and locally:

```bash
docker compose up -d postgres s3 s3-buckets valkey
docker compose run --rm rust cargo test --workspace --all-features --locked
```

## Adding an adapter

The [tutorial of adapters](/plugin-developers/tutorials/adapter/) builds one from an empty folder. The registry of the server is written by the repository check, and CI fails while an adapter folder is not registered. An adapter of another repository is added [as any other plugin](/plugin-developers/life/distributing/).

Code that needs an optional feature asks the port for its capabilities (for example `presign_read` of the storage port), never for the adapter's name.

## How a request goes

1. The server gives the request an id and works out the address of the person behind the trusted proxies.
2. It finds the campus, by the host or the only one there is.
3. Identity proves who calls, with the session or the API token, and leaves a `Caller`.
4. The route of the module reads the request and calls one method of a service.
5. The service checks the permission in the scope, changes its tables and writes its events, in one transaction.
6. After it commits, a worker delivers the events to the listeners, which may enqueue jobs or notify people.

The roles of the process (`server`, `worker`, `scheduler`, or `all`) decide which of these parts run in it. All of them read the same registry of modules.

## The client

The web client is a separate program that knows only the HTTP API: see [the web client](/platform-developers/web-client/).

## Folders

Folders are named after what they hold, without the project prefix: `crates/common`, `crates/db`, `crates/cache`, `crates/server`… The package names keep it (`kampus-cache`), so imports stay unambiguous.
