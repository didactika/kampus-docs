---
title: Pages, widgets and outlines
description: The pages arranged with widgets, the widgets with their sizes and settings, the outlines of courses, the menus and the kinds of record with fields.
sidebar:
  order: 7
---

<!-- Generated from the declarations of Kampus 0.1.0; do not edit. -->

What a campus arranges without code (see [customisation](/administrators/customisation/)). A **widget** goes on the kinds of page it names, within its sizes in columns×rows; an **outline** presents the content of a course. How a plugin adds them is in [widgets](/plugin-developers/types/widget/) and [outlines](/plugin-developers/types/outline/).

## `customise`

Terminology, feature flags, custom fields, layouts, menus and themes resolved through the scope tree.

### Kinds of page

| Page | What it is | Grid | Arranged by each person |
| --- | --- | --- | --- |
| `customise.dashboard` | The home of the site | 12 columns, rows of 72 pixels | yes |

### Menus

| Menu | What it is |
| --- | --- |
| `customise.main` | The main navigation of the site |
| `customise.footer` | The links at the foot of every page |

## `courses`

Categories, courses, sections, groups and group sets.

### Kinds of page

| Page | What it is | Grid | Arranged by each person |
| --- | --- | --- | --- |
| `courses.course` | The page of a course | 12 columns, rows of 72 pixels | no |

### Records with fields of the campus

| Record | What it is |
| --- | --- |
| `courses.course` | Courses |

## `outline_sections`

The sections of a course in their order, each with its activities.

### Outlines

| Outline | How it presents a course |
| --- | --- |
| `outline_sections` | The sections of a course in their order, each with its activities |

## `widget_catalogue`

The courses of the campus, to search, filter and open.

### Widgets

| Widget | What it shows | Sizes | Settings |
| --- | --- | --- | --- |
| `widget_catalogue` | The courses of the campus, to search, filter and open | `customise.dashboard`: 6×5 to 12×16, 8×8 at first | `heading`: text up to 100 characters<br/>`view`: one of `grid`, `list` (default `grid`)<br/>`size`: a whole number from 4 to 48 (default `8`)<br/>`sizes`: text up to 60 characters |

## `widget_course_content`

The sections of the course the reader sees.

### Widgets

| Widget | What it shows | Sizes | Settings |
| --- | --- | --- | --- |
| `widget_course_content`<br/>on every page | The sections of the course the reader sees | `courses.course`: 8×10, as tall as its content | `collapsed`: yes or no (default `false`) |

## `widget_course_grades`

The grades of the reader in the course.

### Widgets

| Widget | What it shows | Sizes | Settings |
| --- | --- | --- | --- |
| `widget_course_grades`<br/>once in a page | The grades of the reader in the course | `courses.course`: 3×3 to 6×8, 4×4 at first | `heading`: text up to 100 characters |

## `widget_course_progress`

The progress of the reader in the course.

### Widgets

| Widget | What it shows | Sizes | Settings |
| --- | --- | --- | --- |
| `widget_course_progress`<br/>once in a page | The progress of the reader in the course | `courses.course`: 3×2 to 6×5, 4×3 at first | `heading`: text up to 100 characters |

## `widget_course_summary`

The summary and dates of the course.

### Widgets

| Widget | What it shows | Sizes | Settings |
| --- | --- | --- | --- |
| `widget_course_summary`<br/>once in a page | The summary and dates of the course | `courses.course`: 4×4 | — |

## `widget_my_courses`

The courses the person takes part in now, with how far they have gone in each.

### Widgets

| Widget | What it shows | Sizes | Settings |
| --- | --- | --- | --- |
| `widget_my_courses` | The courses the person takes part in now, with how far they have gone in each | `customise.dashboard`: 4×4 to 12×16, 8×8 at first | `heading`: text up to 100 characters<br/>`view`: one of `in_progress`, `starred`, `all` (default `in_progress`)<br/>`size`: a whole number from 3 to 24 (default `6`) |

## `widget_notifications`

The latest notifications of the reader.

### Widgets

| Widget | What it shows | Sizes | Settings |
| --- | --- | --- | --- |
| `widget_notifications` | The latest notifications of the reader | `customise.dashboard`: 3×3 to 6×10, 4×5 at first | `limit`: a whole number from 3 to 20 (default `5`) |

## `widget_text`

A heading and a text, on any page.

### Widgets

| Widget | What it shows | Sizes | Settings |
| --- | --- | --- | --- |
| `widget_text` | A heading and a text, on any page | `customise.dashboard`: 2×2 to 12×2, 4×2 at first, as tall as its content<br/>`courses.course`: 2×2 to 12×2, 4×2 at first, as tall as its content | `heading`: text up to 100 characters<br/>`text` (required): text with format, up to 20000 characters of HTML |

## `widget_upcoming`

The dates ahead: of the person on their home, of the course on its page.

### Widgets

| Widget | What it shows | Sizes | Settings |
| --- | --- | --- | --- |
| `widget_upcoming` | The dates ahead: of the person on their home, of the course on its page | `courses.course`: 3×3 to 6×8, 4×4 at first<br/>`customise.dashboard`: 3×4 to 6×12, 4×5 at first | `days`: a whole number from 7 to 90 (default `30`) |

## `widget_welcome`

A greeting in the colours of the brand, with the figures of the reader.

### Widgets

| Widget | What it shows | Sizes | Settings |
| --- | --- | --- | --- |
| `widget_welcome`<br/>once in a page | A greeting in the colours of the brand, with the figures of the reader when it is tall enough | `customise.dashboard`: 6×3 to 12×6, 8×5 at first | `heading`: text up to 100 characters |
