---
title: Reports
description: Who opened what, who has not come in, who took part in an activity and who completed the course, in a file if you want, and how to write to the people of a list.
sidebar:
  order: 8
---

<!-- covers: readReport, exportReport, writeToReport, scheduleReport -->

Available since 0.1.0.

## Where they are

On the page of your course, **More › Reports** has what the people of the course have done in it. You see the ones that your role lets you read:

![The reports of a course](../../../assets/guides/en/course-reports.png)

| Report | What it tells | Permission |
| --- | --- | --- |
| **Course activity** | Who opened the course and its activities, day by day, the latest first | `activities.visits.view` |
| **Who has not come in** | Who takes part and has not opened the course for some days: from one day to a year, a week to begin with | `activities.visits.view` |
| **Participation in an activity** | Who took part in the activity you choose, and who is expected to and has not | `progress.view_all` |
| **Course completion** | Who has completed the course and when, and how much is left to the others | `progress.view_all` |

Teachers hold both permissions from the start, with or without editing. In a course of separate groups you read only about the people of your groups, unless you may see all of them, and an activity you cannot see is not in any report.

## Finding what you need

![Who has taken part in an assignment and who has not, with the button to write to them](../../../assets/guides/en/report-participation.png)

Above each list you narrow it: by a name, by a group, by an activity, between two days or by how many days have gone by, as each report allows. The address of the page keeps what you chose, so you can save it or send it to another teacher, who reads it with their own permissions.

Two things a report never says for certain, because nobody knows them:

- **No data since a date** means that Kampus has counted visits since that day and there is none of this person. What happened before is not known.
- In **Participation in an activity**, a person **took part** when they did what the activity is for: in an assignment, when they handed it in; in a choice, when they chose something. Some activities, such as a page, only know who opened them, and there the report says **Opened it**.

## Writing to them

In a list of people, **Write to them** sends a message to everyone in it, for example to those who have not handed in an assignment. Narrow the list first, press the button, write the message and send it.

- Each person receives it from you in a conversation of their own, and can answer you there.
- They are not told that they were in a list, nor which one, nor who else received it. Write the message with that in mind.
- It goes to those who are in the list when you send it. If someone cannot receive messages from you, you are told how many, without their names.
- A message reaches 500 people at most: when the list has more, the page says so and the button waits until you narrow it. You can write to 1,000 within an hour.

You need `notify.message.many` in the course. Teachers and managers hold it from the start.

## Taking a report to a file

**Export** prepares a file with the whole list as you have narrowed it, to open in a spreadsheet. A long one takes a while: you can leave the page and come back. It appears below, in **Files**, and only you can download it, for a week and while you may still read the report. It holds what you may read at the moment it is written, with the times of the campus.

You need `reports.export`, which teachers and managers hold from the start. You may have five files being prepared at once.

## Receiving it each week or month

**Send by email** has the report arrive on its own. Narrow it as you want it, press the button, say how often and choose who receives it, yourself or others:

![Sending a report each week: how often, and the people who receive it](../../../assets/guides/en/report-schedule.png)

- **Each Monday** it tells of the week before; **on the first of each month**, of the month before. It goes at six in the morning, in the time of the campus.
- You find only people who may read the report and take it to a file. Up to fifty can receive it.
- Each one receives a file of their own, with what **they** may see, and an email with the way to it. The email carries no names and no figures, and the file is removed after a week.
- If someone may no longer read the report, they receive nothing and you are told who. If it is you, it stops.

What you have arranged is under the report, in **Sent by email**, where you change it or stop it. Only you see it, and you can have twenty.

You need `reports.export`.

## What you cannot do yet

There is no way to design a report of your own, with the columns you choose. Take the closest one to a file and go on in a spreadsheet.
