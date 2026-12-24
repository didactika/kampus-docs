---
title: Reference
description: What every module of Kampus declares, generated from the code of each version.
sidebar:
  order: 0
---

These pages are generated from the declarations of the modules of the version you read, so they list exactly what that version has. They are the place to look up a name you met in a guide, in the API or in a log.

| Page | What it lists |
| --- | --- |
| [Permissions](/reference/permissions/) | Every permission, its risks, the lowest scope it applies to and the roles that grant it |
| [Settings](/reference/settings/) | Every setting, what it accepts, where it can be set and who may change it |
| [Features and terms](/reference/features-and-terms/) | The features a scope turns on or off, and the terms a campus can rename |
| [Events](/reference/events/) | Every event, its fields and whether it is audited |
| [Notifications](/reference/notifications/) | Every type of notification and its channels |
| [Jobs](/reference/jobs/) | Every background job and its schedule |
| [Pages, widgets and outlines](/reference/pages-and-widgets/) | Every widget with its sizes and settings, the outlines, the kinds of page and the menus |
| [Activities, conditions and rules](/reference/activities-and-rules/) | Every type of activity, access condition, rule of progress and action of a rule |
| [Adapters](/reference/adapters/) | Every adapter, the addresses it serves and its options |
| [Files, privacy and commands](/reference/data-and-commands/) | Every file area, the personal data each component keeps, and the commands of the server |
| [HTTP API](/reference/http-api/) | Every operation of the HTTP API, with what it takes and answers |
| [Design system components](/reference/components/) | Every component and pattern of `@kampus/ui` with its props |
| [Icons](/reference/icons/) | Every icon, drawn, by its name |
| [Interfaces of installable plugins](/reference/plugin-interfaces/) | What a plugin installed on a running campus may ask of it, and what it answers |

Every installation also serves the complete description of its API, with the schemas (see [the API description](/integrators/api-description/)). The Rust types and services have their documentation in the code; build it with `docker compose run --rm rust cargo doc --no-deps --workspace --target-dir /work/target` and open `target/doc/kampus_module/index.html`.
