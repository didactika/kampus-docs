---
title: Types not built yet
description: The plugin types that are designed, and what to use meanwhile.
sidebar:
  order: 10
---

These types have a place in the design of Kampus and **no contract in the code**. Nothing on this page can be built as a plugin today; the last column says what gets you closest.

| Type | It would add | Meanwhile |
| --- | --- | --- |
| Authentication | A step in signing in | Connect your provider with OpenID Connect, in [the administration](/administrators/accounts/#identity-providers) |
| Report | A report over the data of the campus | A widget with routes of its own, or the [HTTP API](/integrators/) from a reporting tool |
| Question | A type of question for a question bank | — |
| Theme | Tokens and assets for the look of a campus | The [theme editor](/administrators/customisation/#theme) and [customisation packages](/administrators/customisation/#packages), which carry a theme from one campus to another |
| Local | Listeners, jobs, routes and rule actions with nothing to show | A widget plugin can declare all of them; it must also have its widget |

## Plugins as packages

The design also foresees plugins that an administrator installs in a running site, as signed WebAssembly packages. Each would say which capabilities it needs, an administrator would grant them, and it would run apart from the server with limits on its time and memory. It would bring its own tools to scaffold, test and pack.

The declarations you write today (permissions, settings, events, jobs, routes, schema) are the same ones the design uses for packages. Keeping your logic in a service, away from the framework of the server, is the best preparation.

## Taking part

If you need one of these types, say what for in the [issues of Kampus](https://github.com/didactika/kampus/issues). A type gets its crate together with its first plugin, so a real plugin waiting for it is the best argument. See [contributing](/plugin-developers/contributing/kampus/).
