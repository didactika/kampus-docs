---
title: Client side
description: How the client half of a plugin runs, and everything the host package gives it.
sidebar:
  label: The host package
  order: 0
---

The web client is a [Next.js](https://nextjs.org) application in React and TypeScript. The client half of a plugin is a package compiled with it. It exports one object with a `render` function, and everything it uses from the client comes from a small set of packages:

| Import | What it is |
| --- | --- |
| `@kampus/web/host` | The host, **on the server**: reading the API, settings, language, parts of the pages |
| `@kampus/web/host/client` | The host, **in the browser**: language, editable texts, empty states |
| `@kampus/ui` | The [design system](/plugin-developers/client/design-system/) |
| `@kampus/sdk` | The types of the API |
| `@mui/material/…` | MUI, with the look of the campus |
| `react`, `next/link`, `next/image` | |
| `./…` | Your own files |

The repository check refuses any other import. The reason is freedom: what is inside the client can change in any release, and what is in the host is a promise. If you need something else from the client, [propose it for the host](/plugin-developers/contributing/kampus/).

:::note[Status]
A plugin cannot bring npm dependencies of its own yet, nor add pages, menu entries or tabs to the client. It renders where its type says.
:::

## Server and browser

`render` is a **server component**: it runs on the server of the web client, for each request, and only its result reaches the browser. It may be `async`, reads the API directly, and its code is never downloaded.

What reacts to the person (a click, a field, a state) goes in a **client component**, a file that starts with `"use client"`. It runs in both places: once on the server, to draw the first picture, and then in the browser.

```text
index.ts ──► AgendaWidget.tsx        server: reads the API, chooses what to show
                 └─► AgendaList.tsx   "use client": filters when somebody presses
```

- Read on the server and pass **plain data** as props: text, numbers, lists. Functions and classes do not cross.
- Keep client components small. Everything they import is downloaded by every person who opens the page.
- A client component may use the *types* of `@kampus/web/host` (`import type`), and never its functions.
- What it draws the first time must be the same in both places. `Date.now()`, `Math.random()` or `window` while rendering make them differ, and React complains in the console.

## The host on the server

### Reading

| Export | Use |
| --- | --- |
| `optional<T>(path, fallback)` | Reads the API as the person of the request; the fallback when they may not or it does not exist |
| `currentAccount()` | The account that is signed in, or `null` |
| `requestI18n()` | The language: `t`, `date`, `day`, `relative`, `number`, `language`, `direction` |
| `listSizes()` | The page sizes that the campus offers in its lists |
| `catalogueOf(campus)` | The categories and courses of the campus |
| `searchCatalogue(campus, params, language)` | A search in the catalogue, with facets and pages |

They remember their answer during the request, so calling them from several widgets costs one read.

### The settings of a widget

| Export | Use |
| --- | --- |
| `text(settings, key)` | A text, or an empty one |
| `number(settings, key, fallback)` | A number |
| `translated(value, language)` | The text of a translatable setting in a language, or in the first it has |
| `heightOf(size)`, `fitting(size, chrome, each)` | The height in pixels, and how many rows fit |

### Parts of the pages

`CourseCatalogue`, `CourseOutline`, `ProgressCard`, `GradesCard`, `CalendarCard` and `SummaryCard` are the pieces the widgets and the outline of Kampus are made of. `isDone(state)` says whether a state of progress counts as done, and `DAYS_AHEAD` how many days of dates the page of a course reads.

### Types

`WidgetPlugin`, `WidgetProps`, `WidgetSize`, `PageContext`, `OutlinePlugin`, `OutlineProps`, `Inbox`.

## The host in the browser

| Export | Use |
| --- | --- |
| `useI18n()` | The language, as `requestI18n`, and also `languages` and `calendarDay` |
| `EditableText`, `EditableRichText` | A setting shown, and written in place while the page is arranged. Also in the server host |
| `RichText` | Shows rich text that the server cleaned |
| `RichTextEditor` | The rich editor, for a form |
| `registerEditorExtension` | Adds a button to the rich editor |
| `EmptyState` | What a place shows when it has nothing |
| `NotificationRow` | A notification, as in the inbox |
| `translated` | As on the server |

## In this chapter

- [Reading and changing data](/plugin-developers/client/data/)
- [Design system](/plugin-developers/client/design-system/)
- [Themes and colours](/plugin-developers/client/theming/)
- [Icons](/plugin-developers/client/icons/)
- [Forms and editable texts](/plugin-developers/client/forms/)
- [Texts and translation](/plugin-developers/client/translation/)

The rules of [accessibility](/plugin-developers/quality/accessibility/) apply to every component you write.
