---
title: Reports of the campus
description: Who has not been in for some time, how many accounts and enrolments each month brings, and how much space each course takes.
sidebar:
  order: 12
---

<!-- covers: readReport, exportReport, writeToReport, scheduleReport -->

Available since 0.1.0.

**Administration › Reports** tells in figures how the campus is used. You see the reports that your roles let you read:

| Report | What it tells | Permission |
| --- | --- | --- |
| **Who has not signed in** | The active accounts whose person has not been on the campus for some days, those away the longest first | `identity.account.read` |
| **New accounts by month** | How many accounts were made each month, and how many there were until then | `identity.account.read` |
| **New enrolments by month** | How many enrolments were made each month, of how many people and in how many courses | `enrol.enrolment.read` |
| **Storage by course** | How much the files of each course take, the one that takes most first | `files.quota.manage` |

![The accounts of the campus by month, with the button that prepares a file](../../../assets/guides/en/campus-report.png)

You narrow each one over its list: by a name, between two days, or by how many days have gone by. The address of the page keeps what you chose. What each course tells of its own people is [in the course](/teachers/reports/).

## What the figures mean

- **Days and months are those of the campus**, in [its time zone](/administrators/customisation/#the-time-zone-of-your-campus). Choose it before you compare months.
- A person **has been on the campus** when they use it with their session open, not only when they sign in. Creating or importing an account does not count.
- Of a person of whom nothing was recorded, the report says **No data since** a date. It does not know what happened before.
- What was made and deleted since still counts in the month it was made, and a month in which nothing happened is in the list.

## Writing to them

From **Who has not signed in**, **Write to them** sends one message to everyone in the list, each in a conversation of their own and without telling them which list they are in. It reaches 500 people at most, so narrow a longer list first. You need `notify.message.many`, which managers hold from the start. The rest is as [in a course](/teachers/reports/#writing-to-them).

## In a file

**Export** prepares the whole list, as you have narrowed it, for a spreadsheet. It appears below the report when it is ready, only you can download it, and it is removed after a week. You need `reports.export`, which managers hold from the start.

A file with people in it is personal data: keep it no longer than you need it. In Kampus it goes on its own; on your computer it does not.

## Each week or month

**Send by email** has a report arrive on its own each Monday or on the first of each month, to you and to whoever else may read it, each with a file of what they may see. How it works, and how to stop it, is told in [the reports of a course](/teachers/reports/#receiving-it-each-week-or-month).

## How long visits are kept

What people opened in each course is kept for a year, or for as long as you say in **Courses › Activities**. With 0 it is kept for as long as the account. What is older is removed each night, and reports no longer tell of it.

## What there is not yet

You cannot design a report of your own, nor install one as a plugin. To cross data in another way, take a report to a file, or read the [HTTP API](/integrators/) from your reporting tool.
