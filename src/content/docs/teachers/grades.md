---
title: Grades
description: Organising the grade records of your course, setting grades, overriding and locking them, and what learners see.
sidebar:
  order: 7
---

<!-- covers: configureRecords, overrideGrade, viewGrades -->

Available since 0.1.0.

## Where it is

The **Grades** tab of your course has four parts:

| Tab | What you do there |
| --- | --- |
| **Grader report** | A table with a row for each person and a column for each thing graded. Write a grade in its cell. The menu of the cell overrides it, locks it, hides it and shows its history |
| **Setup** | The categories and the grade records: their order, how each one adds up, its weight, its range, the grade to pass, and the formulas |
| **Scales and letters** | How grades are shown, the words and the letters to grade with |
| **Exports** | Ask for the grades in a file, and download it when it is ready |

A learner who opens the same page sees only their own grades.

![The grader report of a course, with three people, an oral exam, the participation graded with words, an essay and the total of the course](../../../assets/guides/en/grader-report.png)

In a course of separate groups you read, change and export only the grades of the people of your groups, unless you may see all the groups.

## The records of a course

The records of a course form a tree. At the top is the course itself, with its total; inside it you add categories to group what is graded, and each category has a total of its own. A **grade record** is one graded thing: a manual item you define (an oral exam, participation) or one of the grades an activity gives, which Kampus creates when the activity declares it. In **Setup**, **Add a category** and **Add a grade record** create them. What a record grades with is its **Type of grade**:

| Type | How you grade |
| --- | --- |
| **Number** | A number between a **Lowest** and a **Highest**, with an optional grade **To pass** |
| **Scale** | A word of a [scale](#scales-and-letters), such as "Good" |
| **Text** | A comment. It has no value |

Only records of numbers count in the totals. The type and the scale cannot change once someone has a grade.

A record also has a **Weight**, and may be **Extra credit**. The buttons to move each record up and down set the order of the columns of the report. Through the API a record can also have a multiplier and an offset; the counted grade is then the grade multiplied and offset, kept inside the range of the record.

When you delete a category, its records move first to the category above, with their grades. A category that holds other categories, or locked records, cannot be deleted until you delete those categories or unlock those records. Manual records can be deleted; the records of an activity disappear with the activity, and a total with its category.

## Setting grades

In **Grader report**, choose a cell and write the grade: Enter keeps it and Escape leaves it as it was. In a record that grades with a scale, you choose one of its words. **Find a person** looks for a name in the whole course, and **Who to show** chooses between those **Taking part**, which is the usual, those **No longer taking part** and **Everyone**. A long list comes in pages. The address of the page keeps what you chose, so you can save it or share it.

An application can set the grades of several people at once through the API: up to 500 in one go, all or none. Sending the same grade again changes nothing, so an import can be repeated safely. Every change is kept as an entry with where it came from (the activity, you, an import), who made it and when, and **History**, in the menu of the cell, is that list of entries.

## Overriding, locking and hiding

They are in the menu of each cell:

- **Override** a grade when the activity gave one you want to replace, with a comment if you want. The override counts until you choose **Clear the override**, even if the activity later sends a new grade; the activity grade is still kept next to it.
- **Lock** a grade to protect it, or a whole record, in **Setup**, to stop all changes to it and its grades; **Unlock** to change again. Sending the same grade to a locked one is not a change and is accepted; a different one is refused.
- **Hide from the person** keeps a grade from them until you choose **Show to the person**; you still see it. Through the API, a record or a grade can be hidden until a date.
- **Leave out of the totals** keeps the grade, but it no longer counts for that person. **Count in the totals** brings it back.

## What people see

A learner sees their own grades when they are shown, and the structure of the records. Whoever may see everyone's grades gets them in the grader report, which loads a page of people at a time; hidden grades are shown only to those who may see hidden content. The same rule applies wherever grades appear, so a hidden grade never leaks through another view.

## Totals

Each category and the course have a **total** that Kampus calculates from the grades of what they contain; you do not grade a total by hand, though you can override it like any grade. The calculation runs in the background a moment after a grade or a setting changes, so a total may lag a few seconds. Choose how a category adds up its contents with its **Calculation method**:

| Method | How it counts |
| --- | --- |
| **Mean** | Every item is worth the same, as a share of its own maximum |
| **Weighted mean** | Each item counts by its weight |
| **Mean weighted by maximum** | Each item counts by its range, so a larger item counts more |
| **Sum** | The grades are added as they are; the maximum of the total is the sum of the maximums |
| **Median**, **Lowest**, **Highest**, **Most frequent** | The middle, the lowest, the highest or the most frequent share |

With **Only grades given count**, an empty grade is left out of the total; without it, it counts as zero. **Extra credit** adds to the total without raising its maximum. **Lowest left out** and **Highest that count** say how many grades to drop or to keep, one or the other; they apply to every method except **Sum**, **Lowest** and **Highest**, and when two grades tie, the item with the larger maximum is dropped first. A total that adds up something hidden is hidden too, so learners never see a number that gives a hidden grade away.

## Scales and letters

![The scales and letters of a course, with how grades are shown, their decimals and a scale](../../../assets/guides/en/scales-and-letters.png)

The **Scales and letters** tab has three parts:

- **How grades are shown**: in points, as a percentage or with letters, and with how many decimals. The grade that is kept never changes, only how everyone in the course reads it.
- **Scales**, to grade with words. **Add a scale** asks for its **Name** and its **Items**, one on each line from the lowest to the highest. Then choose it in **Setup**, in a record of the type **Scale**.
- **Letters**, from which percentage each one applies. **Set the letters** defines those of your course.

Your course starts with the scales and letters of your campus, marked **Defined above**. **Adapt here** makes your own version for the course. Changing the items of a scale never touches the grades already given: the records that use it keep the items they had. [Grading](/administrators/grading/) explains each part in full.

## Formulas

A record you add by hand, or the total of a category or of the course, can compute its grades with a formula instead. **Formula** opens it, in **Setup**: choose a record to add it, or write the other records it reads as `[[` plus the id of the record plus `]]`, and combine them with numbers, `+`, `-`, `*`, `/`, parentheses and the functions `min`, `max`, `sum`, `average`, `round` (with the decimals you want), `floor`, `ceil` and `abs`. For example, a final mark that counts the exam twice: `round(([[exam]] * 2 + [[essay]]) / 3, 1)`, with the ids of both records in place of the names.

Kampus computes formulas with the totals, after the records they read, and always within the range of the record. If one of the records it reads has no grade, the formula gives no grade rather than a wrong one. A formula that would read itself, directly or through a total, is refused when you save it, and so is one that reads a record of another course. While a record has a formula you cannot type its grades by hand, though you can still override one. A record a formula reads cannot be deleted until you change that formula.

## Exporting grades

In **Exports**, **Export the grades** asks for a file with the grades of the course; you need `records.export`. A few minutes later you download a CSV file with one line per person, their name, and one column per record, with what you may see at that moment. Only you can download it, for a week; then it goes, and you can ask again.

## When someone leaves the course

Grades are never deleted when an enrolment ends. The grader report and exports show the people who take part now; an export includes those who left if you turn on **Also those who no longer take part**, and each line says whether the person is still active. If they enrol again, their grades are there as they were.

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
