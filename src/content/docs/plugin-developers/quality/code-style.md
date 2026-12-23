---
title: Code style
description: Headers, comments, names and the checks that keep every plugin readable.
sidebar:
  order: 2
---

A plugin will be read by people who did not write it: whoever installs it, whoever corrects it, and you in a year. The rules are those of the core, and tools check nearly all of them.

## The header

Every source file starts with the notice of the licence and its fields:

| Field | Holds |
| --- | --- |
| `@package` | The crate or the package |
| `@copyright` | The year and the owner |
| `@author` | Who created the file |
| `@license` | `AGPL-3.0-or-later` |
| `@since` | The version of Kampus with which it was added |

Do not write it by hand:

```bash
docker compose -f tools/docs-check/compose.yaml run --rm repo --fix --author "Your Name <you@example.org>"
```

adds it to every file that lacks one, in the syntax of its type. JSON has none, because it has no comments.

## Comments

Every item has a **documentation comment**, public or private: `///` in Rust and `/** */` in TypeScript, and `//!` at the start of each file of Rust. Clippy fails without it.

It says what the item is for and what somebody who uses it must know. It does not repeat its name nor tell how it works:

| No | Yes |
| --- | --- |
| `/// Gets the links.` | `/// A page of the links of the actor, newest first.` |
| `/// Constructor.` | `/// The bookmarks of an installation.` |

If a function returns `Result`, its section `# Errors` says when it fails and with which code. Inside the body, a comment only when the code cannot say *why*.

Everything in English: code, comments, commits and documentation of developers. The texts for people go in `strings/`, in their languages.

## Rust

- `cargo fmt`, with lines of up to 110 characters.
- Clippy in its strict mode, with no warnings. No `unwrap`, `expect`, `println!`, `todo!` or `dbg!` outside tests, and no `unsafe` anywhere.
- One idea for each file. When a file does two things, it is two files.
- Domain types instead of loose texts and numbers: `BookmarkId`, not `Uuid`; an `enum`, not a `String` with three possible values.
- If you must silence a rule, do it on the item, with its reason: `#[allow(clippy::too_many_lines, reason = "one installation written top to bottom")]`.

## TypeScript

- Strict mode. Without `any`; for what comes from outside, `unknown` and a check, or the types of the SDK.
- Props are `readonly`, with a comment for each.
- One component for each file, with the same name.
- A line under the comment of a component shows how it is used: ``/** `<AgendaList heading="" items={…} days={14} />` */``.

## The repository check

```bash
docker compose -f tools/docs-check/compose.yaml run --rm repo
```

| It checks | It refuses |
| --- | --- |
| Layout | A file or a folder that is not in [the layout](/plugin-developers/start/anatomy/#the-folders), a missing `mod.rs`, a test in `src/` |
| Names | A package that does not follow from its folder |
| Dependencies | A plugin that depends on another plugin or on an adapter |
| Imports of the client | Anything outside the [host](/plugin-developers/client/) and the packages you list |
| Texts | A plugin without its name in English, or a setting without its label |
| Connections | Asking another service while one is held |
| Design | A page title or a soft icon tile drawn by hand |
| Registries | A plugin that is not registered; `--fix` registers it |
| Headers | A file without one; `--fix` writes it |

## Commits

[Conventional Commits](https://www.conventionalcommits.org), in English, with the reason in the body:

```text
fix(widget-bookmarks): count the links of a person under a lock

Two requests at once could pass the limit, since each counted before the
other wrote.
```
