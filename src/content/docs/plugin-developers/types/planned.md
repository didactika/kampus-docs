---
title: Types not built yet
description: The plugin types that are designed, and what to use meanwhile.
sidebar:
  order: 21
---

These types have a place in the design of Kampus and **no contract in the code**. Nothing on this page can be built as a plugin today; the last column says what gets you closest.

| Type | It would add | Meanwhile |
| --- | --- | --- |
| Authentication | A step in signing in | Connect your provider with OpenID Connect, in [the administration](/administrators/accounts/#identity-providers) |
| Report | A report over the data of the campus | A module or a plugin the campus is built with [declares its reports](/platform-developers/module-layout/#reports); from an installable one, a widget with routes of its own, or the [HTTP API](/integrators/) from a reporting tool |
| Question | A type of question for a question bank | — |
| Theme | Tokens and assets for the look of a campus | The [theme editor](/administrators/customisation/#theme) and [customisation packages](/administrators/customisation/#packages), which carry a theme from one campus to another |

## Plugins as packages

Widgets and local plugins can also be [installed on a running campus](/plugin-developers/installable/) from a signed package. The other types cannot yet: activities come next, and a campus that receives a package of another one says that it does not run it.

## Taking part

If you need one of these types, say what for in the [issues of Kampus](https://github.com/didactika/kampus/issues). A type gets its crate together with its first plugin, so a real plugin waiting for it is the best argument. See [contributing](/plugin-developers/contributing/kampus/).
