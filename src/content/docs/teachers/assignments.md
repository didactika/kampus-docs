---
title: Assignments
description: Asking for a piece of work, reading what people hand in, grading it and giving it back.
sidebar:
  order: 5
---

<!-- covers: gradeAssignment -->

Available since 0.1.0.

Add an assignment as [any other activity](/teachers/activities/#adding-content). Write the **Instructions**, choose **What is handed in** and give it its dates. That is enough for most of them.

## Its settings

| Setting | What it does |
| --- | --- |
| What is handed in | Files, a text written in Kampus, or both; and how many files at most |
| Opens | Before it the instructions are read and nothing is handed in |
| Due | What comes later is marked as late |
| Last moment to hand in | After it nothing is taken. Without it, late work is |
| Highest grade | What it is graded out of. With 0 you only write comments |

Under **More options** are the size and the kinds of the files, the most words, and these three:

- **Keep drafts**: what people save waits until they hand it in, and then no longer changes unless they take it back. Without it, all they save is handed in.
- **Ask to declare that the work is their own**, with the text of your campus or one of yours.
- **Grade to pass**, which can also be what [completes the activity](/teachers/progress/).

## Who has handed in

The page of the assignment tells you how many people handed in and how many wait to be graded. The **Submissions** tab has them all by name, with where the work of each stands. Search a name, or show only those who have not handed in, those who did it late, those waiting to be graded or those of a group. They can also go by when they handed in, the first first.

![The submissions of an assignment, with where the work of each person stands and its grade](../../../assets/guides/en/submissions.png)

A draft is said to be there and is not shown until its author can no longer change it.

## Grading

**Grade** opens the first that waits. Its work is on one side, with the files a browser can show open in the page, and on the other its grade, your comments and what has happened to it.

![The work of a person with its text and a file, and beside it the grade and the comments](../../../assets/guides/en/grading-assignment.png)

1. Write the grade and the comments. **Attach files** gives files back with them, such as the work with your notes.
2. Press **Save and next**, or `Ctrl` + `Enter` from anywhere on the page. The next one opens with the cursor in its grade.

The arrows at the top go to the one before or after, among those of the list you came from. The grade goes to the [gradebook](/teachers/grades/) at once. If somebody else graded the same work, or its author handed in another version while you were reading, Kampus tells you before saving.

You may grade somebody who handed nothing in. Nobody grades their own work.

If the gradebook has the grades hidden, people read neither the grade nor the comments until you show them. Hide them from the beginning if you want everybody to read them at the same time.

## Grading many at once

When you already know the grades, you do not have to open the work of each person.

**In the list.** Press **Grade in the list** and a field appears beside each name. Write a grade and press `Enter` or the down arrow to go to the next one. You may search, filter and go to other pages while you write: **Save** keeps all of them together. If one cannot be saved, it stays written with the reason.

![Grades being written in the list of submissions, with the bar that saves them](../../../assets/guides/en/grading-in-the-list.png)

**In a spreadsheet.** They are in the menu beside **Grade**:

1. **Download the grades (CSV)** gives you the people of the list with their grades.
2. Write the grades in the column *grade* and save the file as CSV.
3. **Upload grades (CSV)** reads it and shows you which grades would change and which lines are left out. Nothing changes until you save them.

![A sheet of grades before it is saved: the grades that change, with the one there is and the one in the file](../../../assets/guides/en/grades-sheet.png)

A line without a grade changes nothing, and the comments you had written stay.

**Download the work (ZIP)**, in the same menu, takes the work of the list in one file, with a folder for each person. Drafts are not in it.

## Giving work back

**Give back to go on with it** lets the person change the work and hand it in again, even after the last moment to hand in. Say what is left to do: they read it above their work.

## More time for one person

Somebody was ill, or their computer broke. You do not have to leave the list: open the menu at the end of the row of that person, or the one beside their name while you read their work.

- **Give other dates** changes when their work is due and until when it is accepted. The rest keep those of the assignment, and you may write why: only whoever can change the dates reads it.
- **Close handing in** takes nothing else from them from now on. **Open handing in again** undoes it.
- **Use those of the assignment** takes their own dates away.

Their dates are under their name in the list. They are the [exception](/teachers/activities/#exceptions-for-a-person-or-a-group) of that person, so you find them in **More › Exceptions** too. There you also give more time to a whole group.

![The dates of one person: when their work is due, until when it is accepted and why](../../../assets/guides/en/own-dates.png)

## What each one is told

You do not have to write to tell people that:

- their work was given back, or you said something new of it,
- they have other dates,
- less than a day is left and they have not handed in.

Of a new grade tells the gradebook, once people may read it. If you want to know of each piece of work that arrives, turn on **Work handed in to grade** in your [notifications](/learners/notifications/): it comes turned off, as in a large course there are many.

| Permission | What it allows | Default roles |
| --- | --- | --- |
| `activity_assignment.submit` | Hand in work | Learner |
| `activity_assignment.submissions.view` | See the work others handed in | Administrators, Manager, Course creator, Teacher, Non-editing teacher |
| `activity_assignment.grade` | Grade it and give it back | Administrators, Manager, Course creator, Teacher, Non-editing teacher |
| `activities.exception.manage` | Give one person other dates | Administrators, Manager, Course creator, Teacher |
| `activity_assignment.declaration.manage` | Write the declaration of the campus | Administrators |
