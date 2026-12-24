---
title: Limits and failures
description: How much a plugin may use, what happens when it fails, and what to look at when a campus refuses a package.
sidebar:
  order: 10
---

## Each call

| | A page or an action | A job or an event |
| --- | --- | --- |
| Time | 5 s | 60 s |
| Instructions | 1 000 million | 50 000 million |
| Memory | 64 MiB | 64 MiB |
| Asking the campus | 200 times | 5 000 times |
| Requests to the internet | 5 | 50 |
| Answer | 512 KiB | 512 KiB |

They are far from what a page needs. If you get near one, it is nearly always a read inside a loop, or a list without pages.

## Each thing

| | |
| --- | --- |
| Rows of a read; conditions; rows left out before them | 500 and 4 MiB; 20; 100 000 |
| Changes in one `apply` | 500 |
| What an event or a job carries | 64 KiB |
| The wait of a job | 30 days |
| A request to the internet and its answer | 1 MiB each, 10 s |
| A file of the plugin | 1 MiB |
| Tables; columns of one; indexes of one | 40; 60; 12 |
| The package; its component | 11 MiB; 10 MiB |

Those of what is shown are in [views](/plugin-developers/installable/views/#limits).

## When it fails

A failure is a panic, a limit, or a view the campus does not know. A `Problem` is **not** a failure: it is an answer.

- That call ends, and a list of changes that did not finish leaves nothing. The person reads that the plugin is not available, and the rest of the page goes on.
- The campus writes it down. An administrator sees it in the **Failures** tab of the plugin.
- After 5 failures in a row, the campus disables the plugin and tells whoever manages plugins.

So do not use `unwrap` on something that comes from outside. Answer a problem.

## When a campus refuses the package

`kampus plugin pack` makes the same checks as a campus, so most of this is told on your machine:

| It says | Look at |
| --- | --- |
| `the code was not compiled` | What the compiler says above. If it does not find `core` or `std`, `rustup target add wasm32-unknown-unknown` |
| `you may want to retry without the offline flag` | The image of the tool works without a network and has only what a new plugin uses. If yours uses another crate, write `-e CARGO_NET_OFFLINE=false` after `--rm` in the short name of [the first step](/plugin-developers/installable/start/#1-the-tool) |
| `the code is not a plugin` | The line `kampus_sdk::widget!` or `kampus_sdk::pages!`. A crate that asks for the system does not work either: files, threads, clock, random numbers |
| `capabilities.storage: required` | You declare tables, events, jobs or listeners, and not their capability |
| `widget.sizes[0]: size` | The sizes do not go from smallest to largest, or change in a direction that `resize` does not say. With `grows`, the rows are the same in the three |
| `migrations[1].reminder.due_on: optional_or_default` | A column that is added has to be optional or have a default |

Only a campus can tell the rest:

| It says | Look at |
| --- | --- |
| It is not signed, or the publisher is not accepted | The administrator accepts your public key first. The publisher of the manifest and the name they wrote must be the same |
| `widget.sizes[0].page`, `permissions[0].roles` or `listeners[0].event` | That campus has no such page, role or event. Look for its name in [the reference](/reference/) |
| The version is not newer | Raise `version` |
| A step of its tables changed | You touched a `[[migrations]]` that was published. Leave it as it was and add another |

## Security

The campus treats every plugin as if it wanted to harm it. That protects the campus from your plugin; protecting people from each other **inside** your plugin is your work:

- In each read and each change, ask for the rows of who may see them.
- Check in the action what you checked in the page.
- Show what somebody wrote with `Text`: it is never read as HTML.
- Send to the internet only what is needed, and say it in the reason of the capability.

## Next

- [The interfaces](/reference/plugin-interfaces/)
