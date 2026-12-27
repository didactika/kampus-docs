---
title: Activities and materials
description: Adding activities and materials to your course, placing and moving them, and getting back what you delete.
sidebar:
  order: 3
---

<!-- covers: addActivity, restrictAccess, grantException, copyActivity, deleteActivity, resetActivity -->

Available since 0.1.0.

## Editing the content

Turn on **Edit mode** in the bar, on the page of your course. The content is edited where it is read: every section and activity shows what you can do with it.

![The content of a course in the edit mode, with its sections, their activities and the menu of one of them](../../../assets/guides/en/course-content.png)

- **Add an activity or material**, at the end of each section, shows what your campus offers. **Add a section** is at the end of the course.
- **Drag** something by its handle to change the order, or to take it to another section.
- The **pencil** beside a name changes it in place: Enter keeps it, and Escape leaves it as it was.
- The **menu** of each section and activity has the rest: its settings, moving it up, down or to another section, hiding or showing it, duplicating it, its permissions and deleting it. With the keyboard you do everything from this menu.

What you change is saved at once. The edit mode stays on in your other courses until you turn it off.

## The settings of an activity

Open them from its menu, or with the **Settings** tab when you are in the activity. They hold its title, whether participants see it, its content or its file, [who may open it](#restricting-access) and what a person has to do for it to count as done. You save them together.

In the activity, **More** has its **Permissions**, its [**Exceptions**](#exceptions-for-a-person-or-a-group) when its type has dates or limits, and the **Grades given** when it is graded.

## Adding content

Each section of your course holds **course modules**: the activities people do and the materials they read. You add one by choosing its type, giving it a title and placing it in a section, first, last or next to another. Kampus brings these:

| Type | What it is |
| --- | --- |
| Page | A page of text, with headings, lists, tables, links, pictures, sound, video and files |
| File | A file to read in the page or to download, such as a syllabus or slides |
| Folder | Files kept together, to open one by one or download at once |
| Link | An address of another site, of mail or of a telephone |
| Label | A text among the activities, read in the content of the course |
| Assignment | Work that people hand in as files or as a text, and that you grade |
| Choice | A question with options, with or without places, and who chose what |
| Survey | Several questions, with names or without them, and what the answers add up to |
| Forum | Discussions in writing, announcements, or questions everybody answers |

[Folders, links and labels](/teachers/materials/), [assignments](/teachers/assignments/), [choices](/teachers/choices/), [surveys](/teachers/surveys/) and [forums](/teachers/forums/) have what is particular to each.

To put a picture or a file in a page, press its button in the bar of the editor, or drop it or paste it where you want it. A picture shows in its place, and any other file as a link with its name. Describe each picture when the editor asks for it, for those who do not see it. Whoever may open the page may open what is inside, and nobody else.

Plugins add more types, and they appear in the same list.

For each course module you choose whether it is **shown**, **hidden** or **shown only for a while**, and whether it is listed on the course page. A hidden module, or one in a hidden section, is not seen by learners; you still see it, marked as hidden. The file of a material can be read by exactly the people who can see the material.

## Changing, moving and copying

You can edit a course module at any time; if someone else changed it meanwhile, Kampus tells you instead of overwriting their work. Move a module to another place in its section, or to another section of the same course; copy it to any section, and the copy takes the settings, the files, the permissions you gave in it, its records in the grade book and what completes it, and nothing of what people did. Its files do not use more space.

## Starting an activity again

An activity can start again, for another class or after a trial. What people did in it goes: what they handed in, their grades and their progress. What you prepared stays: its settings, its files, its conditions and the exceptions you granted. If a grade of it is locked, nothing is taken away and you are told. Choose **Start again** in the menu of the activity: before doing it, Kampus says what goes and what stays.

## The recycle bin

Deleting a course module sends it to the recycle bin of the course, in **More › Recycle bin**, where it stays 30 days. From there you can restore it to the place where it was, as long as its section still exists. After 30 days Kampus removes it for good, with its file; if removing fails, it stays in the bin with the reason so you can see it.

## Exceptions for a person or a group

Some types, such as quizzes and assignments, let you give, in **More › Exceptions** of the activity, one person or one group a different opening or closing date, due date, cut-off date, time limit or number of attempts, without changing the activity for everyone else. Each person or group has at most one exception per course module; granting another replaces it, and you can add a reason. Kampus decides what applies to someone in this order, setting by setting: their own exception, then the most generous of the exceptions of the groups they belong to (the earliest opening, the latest closing, the largest limit), then the activity itself. A type that does not support exceptions, such as a page, refuses them.

In an activity of separate groups you see, grant and remove only the exceptions of your groups and of the people in them, unless you may see all the groups.

## Restricting access

You can say who may open a course module, or everything in a section, with **access conditions**. Each condition is one of these:

| Condition | It holds when |
| --- | --- |
| Date | Now is after a moment, before a moment, or between both |
| Group | The person belongs to a group you choose, to one of the groups of a set, or to any group of the course |
| Profile | A field of their profile (name, display name, language, time zone) is, is not, contains, starts or ends with a value, or is empty |
| Progress | Another course module of the course is done, not done, passed or failed |
| Grade | A grade of the course is at least a percentage of its range, below one, or between both |

You combine them in a tree: **all** of them, **any** of them, or **not** one of them, and you can nest these as deep as ten levels. Conditions on a section apply to every course module in it and in its subsections, together with their own.

When someone does not meet the conditions, you choose whether they still see the course module listed, without its content, so they know what they have to do, or they do not see it at all. Grades and progress are read as Kampus keeps them, even when the person cannot see their grade yet. Teachers and whoever holds `activities.conditions.ignore` open everything.

Deleting a course module that a progress condition depends on is refused, so you never break a path by accident; you can instead choose to remove those conditions while deleting it. If a group, a set or a grade record that a condition depends on is deleted, that condition can no longer hold: the tree shows it as broken, and the course module stays closed until you fix it.

| Permission | What it allows | Default roles |
| --- | --- | --- |
| `activities.module.manage` | Add, change, move, copy, delete and restore course modules | Administrators, Manager, Teacher, Section leader |
| `activities.exception.manage` | Grant, change and remove exceptions of dates, time limits and attempts | Administrators, Manager, Teacher, Section leader |
| `activities.conditions.manage` | Set and remove the access conditions of course modules and sections | Administrators, Manager, Teacher, Section leader |
| `activities.conditions.ignore` | Open course modules whatever their conditions say | Administrators, Manager, Teacher, Section leader |
