---
title: Grades
description: Organising the grade records of your course, setting grades, overriding and locking them, and what learners see.
sidebar:
  order: 4
---

<!-- covers: configureRecords, overrideGrade, viewGrades -->

Available since 0.1.0.

## Where it is

On the page of your course, **Grades** has three tabs:

| Tab | What you do there |
| --- | --- |
| **Grader report** | A table with a row for each person and a column for each thing graded. Write a grade in its cell. The menu of the cell overrides it, locks it, hides it and shows its history |
| **Setup** | The categories and the grade records: how each one adds up, its weight, its range, the grade to pass, and the formulas |
| **Exports** | Ask for the grades in a file, and download it when it is ready |

A learner who opens the same page sees only their own grades.

## The records of a course

The records of a course form a tree. At the top is the course itself, with its total; inside it you add **categories** to group what is graded, and each category has a total of its own. A **grade record** is one graded thing: a manual item you define (an oral exam, participation) or one of the grades an activity gives, which Kampus creates when the activity declares it. A record has a title, a lowest and a highest grade, an optional passing grade, a weight, a multiplier and an offset. The counted grade is the grade multiplied and offset, kept inside the range of the record.

A category is deleted only when it is empty. Manual records can be deleted; the records of an activity disappear with the activity, and a total with its category.

## Setting grades

Choose a record and set the grades of several people at once: up to 500 in one go, all or none. Sending the same grade again changes nothing, so you can repeat an import safely. Every change is kept as an entry with where it came from (the activity, you, an import), who made it and when, and the history of a grade is that list of entries.

## Overriding, locking and hiding

- **Override** a grade when the activity gave one you want to replace. The override counts until you remove it, even if the activity later sends a new grade; the activity grade is still kept next to it.
- **Lock** a record to stop all changes to it and its grades, or one grade to protect it; unlock to change again. Sending the same grade to a locked one is not a change and is accepted; a different one is refused.
- **Hide** a record or a grade until a date. Until then learners do not see it; you still do.

## What people see

A learner sees their own grades when they are shown, and the structure of the records. Whoever may see everyone's grades gets them in the grader report, which loads a page of people at a time; hidden grades are shown only to those who may see hidden content. The same rule applies wherever grades appear, so a hidden grade never leaks through another view.

## Totals

Each category and the course have a **total** that Kampus calculates from the grades of what they contain; you do not grade a total by hand, though you can override it like any grade. The calculation runs in the background a moment after a grade or a setting changes, so a total may lag a few seconds. Choose how a category adds up its contents:

| Method | How it counts |
| --- | --- |
| Mean | Every item is worth the same, as a share of its own maximum |
| Weighted mean | Each item counts by its weight |
| Simple weighted mean | Each item counts by its range, so a larger item counts more |
| Natural | The grades are added as they are; the maximum of the total is the sum of the maximums |
| Median, lowest, highest, mode | The middle, the lowest, the highest or the most frequent share |

An empty grade is left out of the total or counts as zero, as you choose for the category. **Extra credit** adds to the total without raising its maximum. **Drop lowest** and **keep highest** apply to every method except natural, lowest and highest; when two grades tie, the item with the larger maximum is dropped first. You can also leave one person's grade out of the totals without deleting it. A total that adds up something hidden is hidden too, so learners never see a number that gives a hidden grade away.

## Scales and letters

Instead of numbers, a record can be graded with the items of a **scale**, such as Poor, Fair, Good, Excellent. Administrators and managers define scales in a campus, a category or a course; a scale is available there and below, and the nearest definition of a code wins. Changing a scale creates a new version: records already set up keep the version they were created with, so their grades do not change meaning. A scale record takes the position of an item as its grade, from the first item to the last.

A **letter set** turns a percentage into a letter, with bands that start at a percentage (A from 90, B from 75, and so on); one band starts at 0. It is defined in the same way and the nearest set applies to a course.

## Formulas

A record you add by hand, or the total of a category or of the course, can compute its grades with a **formula** instead. You write the other records it reads as `[[` plus the id of the record plus `]]`, and combine them with numbers, `+`, `-`, `*`, `/`, parentheses and the functions `min`, `max`, `sum`, `average`, `round` (with the decimals you want), `floor`, `ceil` and `abs`. For example, a final mark that counts the exam twice: `round(([[exam]] * 2 + [[essay]]) / 3, 1)`, with the ids of both records in place of the names.

Kampus computes formulas with the totals, after the records they read, and always within the range of the record. If one of the records it reads has no grade, the formula gives no grade rather than a wrong one. A formula that would read itself, directly or through a total, is refused when you save it, and so is one that reads a record of another course. While a record has a formula you cannot type its grades by hand, though you can still override one. A record a formula reads cannot be deleted until you change that formula.

## Exporting grades

With `records.export` you ask for an export of the grades of a course. A few minutes later you get a CSV file with one line per person, their name, and one column per record, with what you may see at that moment. Only you can download it, for a week; then it goes, and you can ask again.

## When someone leaves the course

Grades are never deleted when an enrolment ends. The grader report and exports show the people who take part now; you can ask to include those who left, and each line says whether the person is still active. If they enrol again, their grades are there as they were.

| Permission | What it allows | Default roles |
| --- | --- | --- |
| `records.view_own` | See the own grades and the structure of the records | Everyone in the course |
| `records.view_all` | See everyone's grades and the grader report | Teachers, non-editing teachers, managers, administrators |
| `records.view_hidden` | See hidden records and grades | Teachers, managers, administrators |
| `records.grade` | Set grades | Teachers, non-editing teachers, managers, administrators |
| `records.override` | Override grades | Teachers, managers, administrators |
| `records.lock` | Lock and unlock records and grades | Teachers, managers, administrators |
| `records.hide` | Hide records and grades until a date | Teachers, managers, administrators |
| `records.manage` | Add and change categories and records | Teachers, managers, administrators |
| `records.export` | Export the grades of a course | Teachers, managers, administrators |
