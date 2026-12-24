---
title: The web client
description: How the client is organised, how a page is made, and what the host gives to plugins.
sidebar:
  order: 7
---

The web client (`web/`) is a [Next.js](https://nextjs.org) application in React and TypeScript. It has no rule of its own: it reads the API as the person who is looking, shows it, and sends what they do. What it may import, the design system, themes, icons, forms and texts are the same for the core and for plugins, and are explained in [the client side](/plugin-developers/client/).

## Packages

One npm workspace at the root of the repository:

| Package | Folder | Holds |
| --- | --- | --- |
| `@kampus/web` | `web/` | The application and the host of plugins |
| `@kampus/ui` | `web/ui/` | The design system: tokens, theme, components, patterns, icons |
| `@kampus/sdk` | `web/sdk/` | The types of the API, generated from `openapi.json` |
| `@kampus/<type>-<name>` | `crates/<type>/plugins/<name>/web/` | The client half of each plugin |

## Folders of the application

| Folder | Holds |
| --- | --- |
| `src/app/` | The files of the router only: `page`, `layout`, `loading`, `error` |
| `src/features/<feature>/` | The components and the logic of each part of the client |
| `src/api/` | Asking the API, from the server (`serverApi`, `optional`) and from the browser (`browserApi`) |
| `src/i18n/` | The texts of the client, and what gathers those of each module and plugin |
| `src/theme/` | The theme of the scope of the page |
| `src/host/` | What plugins may use |
| `src/plugins/` | The registries of plugins, **generated** |
| `src/security/` | The content security policy |
| `tests/` | `unit/` with Vitest, `e2e/` with Playwright |

A page of `src/app` is short: it reads what it needs and gives it to a component of `features`. If two features need the same component, it goes to `@kampus/ui` if it knows nothing of Kampus, or to a feature of its own.

## Making a page

1. **Read on the server.** `serverApi` for what the page cannot do without: a failure leads to the error page or to "not found". `optional` for the parts the person may not see.
2. **Show `PageHeader`.** It is the only one that writes the title of a page.
3. **Give plain data** to client components, for what reacts to the person.
4. **Change with `browserApi`**, which adds the `X-Kampus` header and turns a refusal into an `ApiError` with its code and its fields.
5. **Put the texts** in `src/i18n/strings/en.json` and `es.json`.
6. **Add the page to the accessibility test**, `tests/e2e/accessibility.spec.ts`.

A page never decides who may do what. It asks the API, and hides what it would refuse.

## The administration

Its map is `src/features/admin/sections.ts`: the tabs, their groups, and the pages of each with their icon and the permissions that open them. To add a page, add its entry there and two texts: its name, and the same key with `.short` for the line that says what it is for. Each page is a list, an item, a form or settings, always with the same arrangement.

The settings of a module need **no page**: they are drawn from what it declares, grouped by its `group`. `SETTINGS_IN` says the tab and the group where each module of the core shows its settings; those of a plugin go to **Plugins**.

## The frame of a course

Every page under `/courses/[id]` has the head and the tabs of the course, and an activity adds its own under them. The tabs, with who is offered each, are in `src/features/course/frame/tabs.ts`. A new page of a course goes in that list; it draws no way back and no title of the course. An address that leads to nothing answers `404`, and it is decided before the first byte is sent.

## The host of plugins

`src/host/index.ts` and `src/host/client.ts` are a **public interface**. Export something there only if it is going to last, with its comment, and add it to [the host package](/plugin-developers/client/). Taking something out breaks plugins of others: [deprecate it](/plugin-developers/life/deprecations/) first.

## When the API changes

A test of the server fails until its description is written again, and the types of the client come from it:

```bash
docker compose run --rm -e KAMPUS_UPDATE_OPENAPI=1 rust cargo test -p kampus-server the_web_client_knows
docker run --rm -v "$PWD:/repo" -w /repo node:24-slim sh -c "npm run generate -w @kampus/sdk && npm run check -w @kampus/web"
```

The compiler then says every place of the client that has to change.

## Adding to the design system

A component goes in `web/ui/src/components/<Name>/` with its `index.ts`, and a pattern in `patterns/`. Its props have comments, which the [reference](/reference/components/) shows, and it contains no text. It has its test in `web/ui/tests`, with accessibility in light and dark.

An icon is added to the list of `web/ui/scripts/generate-icons.ts`, by its name in Material Symbols, and `npm run icons -w @kampus/ui` writes it.

## Security

Each request has its own nonce, and the policy of the page allows no script without it. So there are no scripts in the HTML, no code from other sites and no `eval`. The browser only talks to its own origin, which passes the API on.

## See also

[Design system](/plugin-developers/client/design-system/) · [Testing](/plugin-developers/quality/testing/) · [Accessibility](/plugin-developers/quality/accessibility/)
