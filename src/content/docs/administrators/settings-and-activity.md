---
title: Settings and activity of the campus
description: Changing the settings of the campus, reading its activity log, following its background tasks and doing again what failed.
sidebar:
  order: 9
---

<!-- covers: changeSetting, monitorTasks, retryDeliveries, reviewAuditLog -->

Available since 0.1.0.

## Settings

The settings of the campus are in **Administration**, a page for each part of Kampus, in the tab of what it is about: **Course settings** in **Courses**, **Account and access settings** in **People**, **Notification and message settings** in **General**, those of each plugin in **Plugins**. The search of the administration is the shortest way: it finds a setting by its name, its help or its key.

The settings of a course are in the **Settings** tab of the course, those of a category in the **Settings** tab of its page, and those of a way of joining or signing in, in **People › Access methods**.

Every part of Kampus declares its settings, which you set for the campus, a category, a course or a section, as each setting allows. A place takes the value of the nearest place above that sets it, unless that place **locks** it; locking a value for the campus keeps every course from changing it. Every change is recorded with the value before and after, and you can go back to the value from above at any time. The [settings reference](/reference/settings/) lists every setting with what it accepts and who may change it.

What you change waits in a bar at the foot until you **save** it. Each setting says when it is inherited, locked, not saved, or needs a restart of the server. Its menu has:

| | |
| --- | --- |
| **Lock for the levels below** | Keeps every category and course from changing it |
| **Take the inherited value again** | Removes yours |
| **History of changes** | Who changed it, when, and from what to what |

If you may set the whole platform, choose the level at the head of the page. The operator can also change settings with [commands](/operators/#settings).

## Activity log

**Administration › Reports › Activity log** tells what happened in the campus: who did what, when and where, such as giving a role, removing an enrolment, overriding a grade or archiving a course. A category has its own in the **Activity** tab of its page, and a course in **More › Activity log**.

![The activity log of what one person did, with its filters and, in each entry, who did it, to whom and which role was given](../../../assets/guides/en/activity-log.png)

Filter it by the person who did it or whom it is about, by what happened and by dates. The filters stay in the address of the page, so you can send it to a colleague who may read the same.

Whoever has `events.audit.view` reads the log of the places they manage; what happened elsewhere is left out. Nobody can change an entry, and entries are kept for two years.

## Background tasks

Work that does not happen while someone waits, such as sending messages, preparing files or recalculating grades, is done apart from the pages. **Administration › System › Background tasks** shows it, the newest first, with the state of each task and every attempt.

- **Repeat** does again a task that failed.
- **Cancel** keeps a waiting task from being done. One in progress stops at its next step, and what it has already done stays.

**Scheduled tasks** lists what repeats, such as deleting the accounts whose time to come back has ended. Each one says when it is done next. You can:

- **Change** when it is done: every few minutes, every hour, every day, every week or with a rule of your own, and in which time zone;
- turn it off: until it is on again, or done by hand, nobody does that work;
- **Do it now**, without changing when it repeats.

![The tasks that repeat, with how often each one is done, when it was last done and when it will be next](../../../assets/guides/en/schedules.png)

These tasks are of the whole installation, so only a person who administers every campus opens these pages, with `tasks.job.manage`. The [jobs reference](/reference/jobs/) lists every task, and the operator has the same with [commands](/operators/#background-jobs).

## What could not be done

When something happens in the campus, other parts of Kampus react: they notify, calculate or bring other data up to date. A reaction that fails is tried again with a growing wait and, after eight attempts, waits for you in **Administration › System › What could not be done**. The rest goes on meanwhile.

Fix first what made it fail, such as a mail server that did not answer, and then press **Try again** on one of them or **Try all again**. The technical detail of each one is there for whoever has to find the cause.

It needs `events.delivery.manage` in every campus. The first tab of the administration warns you when a task or a reaction failed. See also [events and the audit log](/operators/#events-and-the-audit-log) for the operator.
