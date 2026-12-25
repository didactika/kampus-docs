---
title: Your course
description: Preparing a course, its sections, publishing and archiving it, and splitting people into groups.
sidebar:
  order: 1
---

<!-- covers: organiseSections, manageGroups, chooseCourseLayout, arrangeLayout -->

Available since 0.1.0.

## Where each thing is

Every page of your course has the same **tabs**:

| Tab | What you do there |
| --- | --- |
| **Course** | See it as it is read and, with the edit mode on, [edit its content](/teachers/activities/#editing-the-content) and [arrange its page](#the-page-of-your-course) |
| **Settings** | Its names, its summary, its dates, its language, and how it works |
| **Participants** | [Enrol people](/teachers/enrolling-people/), decide requests, and make groups |
| **Grades** | [Grade](/teachers/grades/), and set how it is graded |
| **Activities** | See every activity and material by type |
| **Progress** | [Follow the progress](/teachers/progress/) of everyone |
| **More** | The calendar, the roles and permissions, the activity log, the recycle bin and **View as** |

You see only the tabs your role lets you use. On a narrow screen, those that do not fit are in **More**.

## Preparing it

A new course is a draft with one untitled section, and you, its creator, own it and teach it. In **Settings**, give it a short name, unique in the campus, a full name, and optionally a code, a summary, dates and a language. The layout (topics by default) only decides how the course is presented: changing it keeps every section. If you give the course a language, everybody reads its pages in it, whatever their own; the bar, the menus and the foot of the page stay in the language of each person.

When someone changed the course while you were editing it, Kampus asks you to reload instead of overwriting their change.

## Sections

Sections organise the course. A section can hold other sections, as deep as you like, and you place each one first, last, or right before or after another. Moving a section moves everything inside it, sections and permissions included, and changes nothing else.

Each section is shown, hidden, or shown only between two dates. Hiding a section hides what is inside it from learners; you still see it, marked as hidden. Showing it again brings back exactly what was there.

Deleting a section deletes the sections inside it too, but you can restore it, with everything deleted with it. A section whose parent is deleted comes back with its parent.

## Publishing and archiving

Publish the course when it is ready. You can take it back to draft while nobody takes part in it. When a course ends, archive it: everything stays, read-only, until you publish it again. As an owner you can also schedule its deletion, which happens after 14 days unless you cancel it; cancelling brings it back to draft.

## Groups

Groups split the people of the course. Each group has a name unique in the course, and can be limited to one section: then only people who see that section can join it. Who sees a group is up to you:

| Shown to | Who sees the group and its members |
| --- | --- |
| Everyone | Everyone in the course |
| Members | Its members; others do not see it |
| Each member only | Each member sees the group and only themselves |
| Nobody | Only those who manage groups |

A group shown to each member only, or to nobody, cannot be used to work in groups, since its members could not see each other.

You add people by hand. Parts of Kampus, such as enrolment, can also add people to a group; removing someone by hand never removes what they added, and they never remove who you added.

Sets of groups gather groups of the course, for example the lab groups; a group can be in several sets, and once in each.

## Words and custom fields

Your campus may call courses, sections or categories by other names, and you can rename them in your own course too, per language: a course can call its sections "weeks". A word your campus locks stays as it is. If groups are turned off where your course is, you cannot create groups, and the existing ones stay.

Your campus may also give courses custom fields, such as credits or a level. Fill them in for your course in **Settings**, with `customise.field.edit`, which teachers hold; each value must fit its field (a number, a date, one of its choices…), and clearing it leaves the field empty. Private fields are shown only to people who may see them.

## The page of your course

The page of your course is made of widgets on a grid: its content, its summary, the progress and the grades of whoever looks, the next dates, or a text of yours, such as your office hours. To arrange it, turn on **Edit mode** in the bar:

- **Add widget** offers those that a course may have. Drag them to move them, and drag their edges to resize them.
- Texts are written on the widget itself, in each language of the campus.
- **Pin its position** keeps a widget where it is. Otherwise it rises to the ones above it.
- The content and the summary are always there. They can be moved, but not removed.
- A widget with a lock was placed by your campus or your category, and stays as they left it.

Everyone in the course sees the page as you arrange it. **Restore the original widgets** goes back to the one of your campus: it asks first, and what the course teaches does not change.

**Presentation of the course content** (its sections one under another, or another way your campus has installed) is in **Settings › How it works**. The colours come from the theme of your campus.
