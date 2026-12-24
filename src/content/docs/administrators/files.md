---
title: Files and quotas
description: How files are kept, who reads them, and limiting how much space a campus, a course or a person may use, and what courses may show of other sites.
sidebar:
  order: 5
---

<!-- covers: allowEmbeddedSites -->

Available since 0.1.0.

## How files are kept

Every file belongs to something: a profile picture to a person, and later the material of an activity or a submission to theirs. Whoever may see that something may read its file, and nobody else; a file nobody attached to anything within a day is removed. The same content is stored once, however many files use it, and content no file uses any more is deleted after seven days.

When the operator configures a malware scanner, every upload is scanned before it is kept, and infected content is refused with `files.infected`; it is never stored. Pictures get thumbnails of at most 256 pixels a side, made once in the background and kept beside the original, which never changes. Links to files last five minutes. Content that could run in a browser, such as HTML or SVG, is only ever downloaded, never opened inside Kampus.

## What courses send and show

Two settings of the campus say how far the materials of its courses go:

| Setting | What it does |
| --- | --- |
| Largest folder downloaded at once | Up to which size a folder may be downloaded whole, in megabytes: 500 from the start. With 0, no folder is offered whole. Its files can always be opened one by one |
| Sites shown inside a page | The sites a link may show inside the page of a course, one per line, such as `video.example.org`; with `*.example.org`, every site under that name. It is empty from the start, so every link opens apart; the campus itself is never shown inside, even if the list names it |

A site shown inside a page looks like a part of your campus, so add only those you trust. What it does with the data of whoever visits it follows its own rules.

## Quotas

With `files.quota.manage` you limit how much space files may take:

| Quota | Counts |
| --- | --- |
| Of a campus, a category, a course or a section | The files of that place and of every place inside it: a limit on a category covers all its courses |
| Of a person | The files that person uploaded, wherever they are |

A file counts from the moment it is attached to what owns it until it is removed. When an upload would go over a limit, Kampus refuses it before it starts, with `files.quota_exceeded`; if two uploads race for the last space, only the one that fits is kept. Without a limit, nothing is refused.

| Permission | What it allows | Default roles |
| --- | --- | --- |
| `files.quota.manage` | Set the quotas of places and people, and the largest folder downloaded at once | Administrators, Manager |
| `activity_link.sites.manage` | Choose the sites links may show inside a page | Administrators |
