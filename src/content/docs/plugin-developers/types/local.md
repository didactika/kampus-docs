---
title: Local plugins
description: Plugins with nothing to show on a page, for exchanges with other systems, nightly tasks and actions of rules.
sidebar:
  order: 4
---

A **local plugin** adds something to Kampus that has no place of its own on a page: the exchange with the system of the academic office, a register that other systems read, a task of every night, an action for the [rules](/administrators/customisation/) of a campus. It goes in `crates/local/plugins/<name>`.

## Do you need one?

| You want to… | Use |
| --- | --- |
| Read or change data from another system | The [HTTP API](/integrators/) with a token. No plugin |
| Copy what happens to another system, a few times a day | The [HTTP API](/integrators/) from that system. No plugin |
| React inside the transaction of Kampus, keep data next to its own, or answer routes it does not have | A local plugin |
| Show something too | A [widget](/plugin-developers/types/widget/) or an [activity](/plugin-developers/types/activity/): both may declare everything a local plugin can |

## What it declares

Whatever a module may, except a widget, an outline or a type of activity. The usual pieces are:

| Piece | Guide |
| --- | --- |
| Listeners of events | [Events](/plugin-developers/apis/events/) |
| Jobs and their schedules | [Jobs](/plugin-developers/apis/jobs/) |
| Tables and a service | [Database](/plugin-developers/apis/database/) |
| Routes for other systems | [HTTP routes](/plugin-developers/apis/http/) |
| Actions for rules | [Customisation](/plugin-developers/apis/customisation/) |
| Settings, commands and permissions | [Settings](/plugin-developers/apis/settings/), [commands](/plugin-developers/apis/commands/), [access](/plugin-developers/apis/access/) |

```rust
pub const MODULE: Module = Module {
    name: "local_registry",
    manifest: kampus_common::manifest!(),
    summary: "Tells the academic office who finished each course",
    settings: crate::settings::SETTINGS,
    listeners: crate::observers::LISTENERS,
    jobs: crate::jobs::JOBS,
    services: Some(crate::service::register),
    ..Module::EMPTY
};
```

It depends on `kampus-local`, and its conformance test is the one of every type:

```rust
#[test]
fn the_plugin_keeps_the_rules_of_the_local_type() {
    let problems = kampus_local::conformance::problems(&kampus_local_registry::MODULE);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
```

## Texts

A local plugin has no package for the client, but it does have texts: `web/strings/en.json` with `local_registry.name`, `local_registry.setting.<key>` and those of its permissions and notifications. The administration shows its settings with them.

## Checklist

- [ ] Every route checks a permission of its own.
- [ ] Every job and every listener may run twice with the same result.
- [ ] A system that does not answer delays its own job, and nothing else: calls to other systems are made in jobs, never in a route or in a listener.
- [ ] The secrets it needs come from the configuration of the operator, not from a setting that administrators can read.
- [ ] What it keeps or sends about people is in its [privacy handler](/plugin-developers/apis/privacy/).
