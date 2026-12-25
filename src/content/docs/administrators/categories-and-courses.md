---
title: Categories and courses
description: The category tree of a campus, creating courses, their lifecycle, hidden content and deleting.
sidebar:
  order: 3
---

<!-- covers: manageCategories, createCourse, enrolPeople, manageEnrolment, linkEnrolmentSource -->

Available since 0.1.0.

## Where it is

**Administration › Courses › Categories and courses** has the tree of categories beside the courses of the one you choose. **Create** makes a category or a course there. Drag a course or a category onto another category to move it, or use **Move**. With several courses chosen, you publish, archive or move them together.

A category has its page here, with tabs: its details, the roles given there, the permissions that change there, its settings and its activity.

A course is administered in the course itself, where its teachers work too. Choosing it in the list opens it:

| In the course | What it has |
| --- | --- |
| **Settings** | Its details, such as its name, its dates and its category, and the settings that change in it |
| **More › Roles and permissions** | The roles given there, and the permissions that change there |
| **More › Activity log** | What happened in it |

In the tab **Grades**, [Grading](/administrators/grading/) has the scales and the letters every course can use.

## Categories

Courses live in a tree of categories under the campus. A category can hold courses and other categories, as deep as you need. With `courses.category.manage` you create, rename, describe, move and delete categories; holding it in a category lets you manage everything below it.

The order of categories is your own: you place each one first, last, or right before or after another, and moving one never changes the others. A category's code is optional and unique in the campus, whatever its capital letters. You can only delete an empty category: move or delete its courses and categories first.

Moving a category moves everything in it, and the roles people hold there move with it.

## Creating a course

With `courses.course.create` in a category, a person creates courses in it. A new course is a **draft** with one untitled section. Its creator becomes its **owner** and a **teacher** in it, so they can prepare it straight away. A course's short name is unique in the campus, whatever its capital letters, and so is its code when it has one. When a course has dates, it ends after it starts.

Give the **Course creator** role in a category to the people who should create courses there.

## Lifecycle

| State | What it means |
| --- | --- |
| Draft | Being prepared |
| Published | Open to its participants |
| Archived | Kept read-only: nothing in it can change until it is published again |
| Deletion scheduled | Deleted when the grace period ends (14 days) |

Teachers publish a course and take it back to draft, as long as nobody takes part in it. Archiving and unarchiving need `courses.course.archive`. Its owners, or people with `courses.course.delete`, schedule its deletion from any state, and cancelling it brings the course back to draft. A teacher who does not own the course cannot delete it.

## Hidden content

Each category, course and section is shown, hidden, or shown only between two dates. Hiding something never changes what is inside it: a learner sees a course only when the course and every category above it are shown, so hiding a category and showing it again brings back exactly what was there, including a course that was hidden on its own.

People with `courses.hidden.view` see hidden content, marked as hidden. Administrators, managers, teachers, non-editing teachers and section leaders hold it in their scope.

## Course permissions

| Permission | What it allows | Default roles |
| --- | --- | --- |
| `courses.category.manage` | Create, edit, move and delete categories | Administrators, Manager |
| `courses.course.create` | Create courses in a category | Administrators, Manager, Course creator |
| `courses.course.update` | Edit a course, publish it and take it back to draft | Administrators, Manager, Teacher |
| `courses.course.archive` | Archive a course and bring it back | Administrators, Manager, Teacher |
| `courses.course.delete` | Schedule and cancel the deletion of a course; its owners may too | Administrators, Manager |
| `courses.hidden.view` | See hidden categories, courses and sections | Administrators, Manager, Teacher, Non-editing teacher, Section leader |
| `courses.section.manage` | Add, edit, move, hide and delete sections | Administrators, Manager, Teacher, Section leader |
| `courses.groups.manage` | Create groups and group sets and manage their members | Administrators, Manager, Teacher |
| `courses.groups.access_all` | See and work with every group | Administrators, Manager, Teacher, Non-editing teacher |

The group mode of a course, a section or an activity is the setting `courses.group_mode` (`none`, `separate` or `visible`), set by who holds `courses.groups.manage` there; a section takes the mode of its course unless it sets its own.

## Enrolment permissions

| Permission | What it allows | Default roles |
| --- | --- | --- |
| `enrol.instance.manage` | Add, change and delete the enrolment methods of a course | Administrators, Manager, Teacher |
| `enrol.enrolment.manage` | Enrol people, change and remove their enrolments | Administrators, Manager, Teacher |
| `enrol.enrolment.read` | See the participants of a course | Administrators, Manager, Teacher, Non-editing teacher |
| `enrol.request.decide` | Approve or reject requests to join | Administrators, Manager, Teacher |
| `enrol.self` | Enrol oneself where a course allows it | Administrators, Manager, Authenticated user |

Scheduled jobs keep enrolments up to date: `enrol.sync` brings the enrolments of system groups in step with their groups every 15 minutes, and `enrol.run_expiry` applies the expiry rule to the enrolments that ended every hour. `kampus-server enrol sync` and `kampus-server enrol run-expiry` run them at once, for example after linking a course to a new system group.
