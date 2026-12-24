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
| `@kampus/web/host/client` | The host, **in the browser**: changing data, uploads, forms, language, editable texts |
| `@kampus/web/host/lists` | Where the pages of a [long list](/plugin-developers/client/data/#long-lists) are read, in both |
| `@kampus/ui` | The [design system](/plugin-developers/client/design-system/) |
| `@kampus/sdk` | The types of the API |
| `@mui/material/…` | MUI, with the look of the campus |
| `react`, `next/link`, `next/image` | |
| `./…` | Your own files |
| What your `package.json` lists in `dependencies` | [Packages of your own](#packages-of-your-own) |

The repository check refuses any other import. The reason is freedom: what is inside the client can change in any release, and what is in the host is a promise. If you need something else from the client, [propose it for the host](/plugin-developers/contributing/kampus/).

:::note[Status]
A plugin renders where its type says: a widget on a page of widgets, an outline in the content of a course, an activity in its page, with [tabs of its own](/plugin-developers/types/activity/#pages-of-its-own) beside it. It cannot add other pages, menu entries or tabs to the client.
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
- A server component takes from a file marked `"use client"` only its components and types. A constant or a function that both need goes in a third file, without the mark.
- What it draws the first time must be the same in both places. `Date.now()`, `Math.random()` or `window` while rendering make them differ, and React complains in the console.

## The host on the server

### Reading

| Export | Use |
| --- | --- |
| `serverApi<T>(path)` | Reads the API as the person of the request. A refusal is an `ApiError` |
| `optional<T>(path, fallback)` | The same, with a fallback for when they may not or it does not exist |
| `ApiError` | What a refusal is: `status`, `code`, `params` and `fields` |
| `currentAccount()` | The account that is signed in, or `null` |
| `currentName()` | The name to greet that person by, or an empty text |
| `requestI18n()` | The language: `t`, `date`, `day`, `relative`, `number`, `language`, `direction` |
| `requestTerms(scope)` | The [words of the campus](/plugin-developers/client/translation/#the-words-of-the-campus) |
| `listSizes()` | The page sizes that the campus offers in its lists |
| `catalogueCount(…)`, `searchCatalogue(…)` | The size of the catalogue, and a search in it with facets and pages |
| `myCourses(campus, { view }, language, limit)`, `myCoursesCounts(campus, language)` | The courses the person takes part in, with how far they have gone in each, and how many they have in progress, upcoming, past, starred and hidden |
| `datesAhead(days)` | What the person has in the coming days, across everything they follow |

They remember their answer during the request, so calling them from several widgets costs one read.

### The settings of a widget

| Export | Use |
| --- | --- |
| `text(settings, key)` | A text, or an empty one |
| `number(settings, key, fallback)` | A number |
| `translated(value, language)` | The text of a translatable setting in a language, or in the first it has |
| `heightOf(size)`, `fitting(size, chrome, each)` | The height in pixels, and how many rows fit |

### Parts of the pages

| Export | Use |
| --- | --- |
| `CourseCatalogue`, `CourseOutline`, `ProgressCard`, `GradesCard`, `CalendarCard`, `SummaryCard` | The pieces the widgets and the outline of Kampus are made of |
| `EmptyState` | What a place shows when it has nothing |
| `gradeText(t, number, grade, record, showing)` | A grade as its course shows it: a number, a letter, an item of a scale |
| `isDone(state)` | Whether a state of progress counts as done |
| `advanceOf(modules, progress, tracked)` | How many of some activities are done, of those that count: `{ done, total }` |
| `DAYS_AHEAD` | How many days of dates the page of a course reads |

### Types

`WidgetPlugin`, `WidgetProps`, `WidgetSize`, `PageContext`, `OutlinePlugin`, `OutlineProps`, `ActivityPlugin`, `ActivityProps`, `ActivityPage`, `ActivityPageProps`, `CatalogueCount`, `OwnCourses`, `DatesAhead`, `Showing`, `Terms`, `TermForms`, `Inbox`.

## The host in the browser

| Export | Use | More |
| --- | --- | --- |
| `browserApi<T>(path, { method, body, headers })` | Asks the API, with the session | [Data](/plugin-developers/client/data/#changing-in-the-browser) |
| `versioned(version)` | The header that refuses a change over someone else's | [Data](/plugin-developers/client/data/#two-people-at-the-same-time) |
| `useAction(ending)` | Runs what a button does: busy, the result in a toast, the errors of each field | [Data](/plugin-developers/client/data/#changing-in-the-browser) |
| `useRead(address)` | Reads what shows after the page is drawn | [Data](/plugin-developers/client/data/#reading-in-the-browser) |
| `usePolling(ask, milliseconds)` | Asks again every so often, less when it fails | |
| `explain`, `fieldProblems`, `ApiError`, `Cancelled` | The words of a failure, when `useAction` is not enough | [Data](/plugin-developers/client/data/#when-the-api-refuses) |
| `FormDialog` | A form in a dialog | [Forms](/plugin-developers/client/forms/#in-a-dialog) |
| `UploadField`, `uploadFile`, `uploadWords`, `sizeText` | Adding files | [Forms](/plugin-developers/client/forms/#files) |
| `signedUrl`, `FileThumbnail` | Showing them | [Forms](/plugin-developers/client/forms/#files) |
| `EditableText`, `EditableRichText` | A setting shown, and written in place while the page is arranged. Also in the server host | [Forms](/plugin-developers/client/forms/#texts-edited-in-place) |
| `RichText`, `RichTextEditor`, `registerEditorExtension` | Text with format: shown, written, and a button of yours | [Forms](/plugin-developers/client/forms/#rich-text) |
| `useI18n()` | The language, as `requestI18n`, and also `languages` and `calendarDay` | [Translation](/plugin-developers/client/translation/) |
| `useTerms(scope)` | The words of the campus | [Translation](/plugin-developers/client/translation/#the-words-of-the-campus) |
| `EmptyState`, `translated` | As on the server | |
| `NotificationRow`, `useUnread` | A notification as in the inbox, and how many are not read | |
| `CourseCard`, `CourseProgress` | A course as a card, and how far the person has gone in it | |
| `activityHref(course, module, page)` | The address of an activity, or of a page of its own | [Activities](/plugin-developers/types/activity/#pages-of-its-own) |

## Packages of your own

A plugin may bring npm packages. List each in `dependencies` of `web/package.json`, with an exact version, and import it:

```json
"dependencies": {
  "qrcode-generator": "1.4.4"
},
"peerDependencies": {
  "@kampus/sdk": "*",
  "@kampus/ui": "*",
  "@kampus/web": "*",
  "@mui/material": "*",
  "react": "*"
}
```

- What Kampus already has goes in `peerDependencies`: React, Next, MUI, Emotion and the packages of Kampus. Two copies of one of them on a page do not know each other, and the check refuses it.
- A package used in a client component is downloaded by whoever opens the page. The build has a [budget](/plugin-developers/quality/performance/) and says when a page passes it. Load a heavy one only when it is needed, with `lazy(() => import("./Chart"))`.
- It is code that runs with the session of the person. Look at who maintains it, at its licence and at what it brings with it.
- It cannot call other servers from the browser: the security policy of the page blocks it.

## In this chapter

- [Reading and changing data](/plugin-developers/client/data/)
- [Design system](/plugin-developers/client/design-system/)
- [Themes and colours](/plugin-developers/client/theming/)
- [Icons](/plugin-developers/client/icons/)
- [Forms and editable texts](/plugin-developers/client/forms/)
- [Texts and translation](/plugin-developers/client/translation/)

The rules of [accessibility](/plugin-developers/quality/accessibility/) apply to every component you write.
