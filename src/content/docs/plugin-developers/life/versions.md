---
title: Versions and compatibility
description: Numbering a plugin, saying which releases of Kampus it works with, and following Kampus as it changes.
sidebar:
  order: 1
---

## The version of your plugin

It is [semantic](https://semver.org): `MAJOR.MINOR.PATCH`.

| Raise | When |
| --- | --- |
| `PATCH` | You correct something, without changing what it offers |
| `MINOR` | You add something, and what existed goes on working |
| `MAJOR` | Something that others use stops working or works differently: a route, an event, a setting, a permission |

It is written in **three** places, and they must be the same: `version` in `Cargo.toml`, `component.version` in `version.toml` and `version` in `web/package.json`. The samples of this guide take that of Kampus (`version.workspace = true`), because they live in its repository. A plugin of its own has its own:

```toml
# Cargo.toml
[package]
name = "kampus-widget-agenda"
version = "1.2.0"
edition.workspace = true
```

```toml
# version.toml
[component]
version = "1.2.0"
maturity = "stable"
kampus = ">=0.1.0, <0.2.0"
date = "2030-03-01"

[requires]
calendar = ">=0.1.0, <0.2.0"
customise = ">=0.1.0, <0.2.0"
```

If the first two differ, the crate does not compile.

## The releases of Kampus it works with

`component.kampus` is a range, as in Cargo. Outside it the server **refuses to start** and says why, which is much better than failing later in front of a teacher.

Write a range you have tested. While Kampus is in `0.x`, each minor version may change what plugins use, so put a limit at the next one: `>=0.1.0, <0.2.0`. When a new version arrives, try it, correct what is needed and widen the range.

`[requires]` does the same for each core module you use. The operator sees both with `kampus-server components`, before upgrading.

## Maturity

| `alpha` | Under construction; anything may change |
| --- | --- |
| `beta` | Complete, and being tested |
| `rc` | Expected to be the next stable one |
| `stable` | Ready to be used |

It informs, and forbids nothing.

## What Kampus promises

Within a major version, from 1.0 on, the HTTP API, the host package, the events, the settings and the names of what is declared only change in a compatible way. What is going to disappear is announced first, in the [changelog](/releases/changelog/), and goes in the next major version.

Until 1.0 there is no such promise. Read the changelog of each version before widening your range: it says, under *Changed* and *Removed*, what concerns whoever writes plugins.

### When the descriptor grows

`Module` has a field for each kind of contribution, and all are written. When a version of Kampus adds one, the compiler says which one is missing:

```text
error[E0063]: missing field `outlines` in initializer of `Module`
```

Add it empty (`outlines: &[],`) and you are done. It also means that a plugin compiled for the previous version **does not compile** with the new one until you add it, so this is one more reason for the limit in the range.

## Trying a new version

1. Take the new release of Kampus, with your plugin in its place.
2. `repo --fix`, and correct what it says.
3. Run the [tests](/plugin-developers/quality/testing/#before-publishing), and build the client.
4. Upgrade a **copy** of an installation with data, and look at it.
5. Widen `component.kampus`, and publish a version of yours.

## See also

[Upgrades and data](/plugin-developers/life/upgrades/) · [Versions of Kampus](/releases/versions/)
