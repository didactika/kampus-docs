---
title: Courses and groups
description: Categories, courses, sections, groups and what a person sees of them.
sidebar:
  order: 10
---

`Courses` owns the tree of categories, the courses with their sections, and their groups. Each has a scope, for permissions and settings, and a visibility: shown, hidden, or shown between two dates.

## Reading

| Method | Gives |
| --- | --- |
| `course(id)`, `course_in(&mut tx, id)` | A course: names, code, dates, state, `scope`, `campus`, `category` |
| `sections(actor, course)` | The sections the actor sees, in order, each followed by those inside it |
| `section(id)`, `section_in(&mut tx, id)` | A section |
| `categories(actor, campus, parent)` | The categories under another, as the actor sees them |
| `catalogue(actor, campus, root, query)` | The courses the actor finds, with search, facets, order and pages |
| `named(&[scope])` | The names of the courses and categories of some scopes, in one read |
| `find_by_reference(kind, campus, reference)` | What another system knows by its identifier |

`course(id)` and `section(id)` **check nothing**: they are for components that already decided. Before showing something of a course, ask:

```rust
let course = courses.course(id).await?;
if !courses.sees(&actor, course.scope).await? {
    return Err(Error::not_found("widget_example.course_not_found"));
}
```

`sees` looks at the whole way up. A course inside a hidden category is hidden, unless the person holds `courses.hidden.view`.

Seeing a course is not taking part in it:

```rust
if courses.takes_part(course.id, account).await? { /* enrolled, now */ }
```

## Data of your own about a course

Point to it with a foreign key and `Cascade`, and use its scope for permissions and settings:

```rust
self.access.require(actor, MANAGE, course.scope).await?;
let on = self.settings.resolve(ENABLED, course.scope).await?;
```

An archived course is frozen: any `require` of a permission that writes fails there, so your data becomes read-only without a line of yours.

## Groups

| Method | Gives |
| --- | --- |
| `groups(actor, course)` | The groups the actor sees |
| `groups_of(course, account)` | Those a person belongs to |
| `group_members_of(group)` | Their members, for a component that follows them |
| `add_module_member(NAME, group, account)` | Adds a member **on behalf of your component** |
| `remove_module_member(NAME, group, account)` | Removes only what your component added |

Groups have their own visibility. A learner may belong to a group without seeing it, or see it without seeing who else is there. Use the methods with an actor when you show them.

How people work in groups in a place (`none`, `separate`, `visible`) is the setting `courses.group_mode`. If your plugin shows the work of some people to others, respect it.

## Activities

`Activities` owns what sections hold:

| Method | Gives |
| --- | --- |
| `available_modules(actor, section, services)` | What the actor sees in a section, each with whether they may open it |
| `available_module(actor, id, services)` | One, without its settings when it cannot be opened |
| `effective_values(module, account)` | Its dates, time limit and attempts for one person, with their exceptions |
| `course_of_module(id)`, `scope_of(id)` | Where it is |

A plugin adds a type of its own with an [activity](/plugin-developers/types/activity/).

## Events

`courses.course_created`, `courses.course_state_changed`, `courses.course_deleted`, and those of [`activities`](/reference/events/#activities).

## In the client

On the page of a course, a widget receives all this already read, as the reader sees it: see [widgets](/plugin-developers/types/widget/#rendering).

## See also

[Operations of courses](/reference/http-api/#courses) · [Enrolment](/plugin-developers/apis/enrolment/)
