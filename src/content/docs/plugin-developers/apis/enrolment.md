---
title: Enrolment
description: Who takes part in a course, enrolling people from a plugin, and reacting to enrolments.
sidebar:
  order: 11
---

An **enrolment** ties a person to a course through a configured method, for a period, with a status. It gives the person a role in the course. Somebody **takes part** when they have at least one active enrolment within its period.

## Who takes part

| Question | Ask |
| --- | --- |
| Does this person take part now? | `courses.takes_part(course, account)` |
| Since when, without a break? | `courses.taking_part_since(course, account)` |
| Everyone who does, for work in the background | `courses.participants_of(course)` |
| The list a teacher sees, with status and dates | `enrol.participants(actor, course, active_only)`; it needs `enrol.enrolment.read` |
| The same with names | `enrol.named_participants(actor, course, active_only)` |

Do not decide what somebody may do by whether they take part: for that there are [permissions](/plugin-developers/apis/access/). A manager is not enrolled, and an assistant may be enrolled without being a learner.

## Enrolling

```rust
let results = enrol
    .enrol(&actor, instance, &[account], Period::default())
    .await?;
for (account, result) in results {
    // each person on their own: one may fail and the others not
}
```

`instance` is a method configured in the course, a *method instance*, of the kind `manual`. The actor needs `enrol.enrolment.manage` and a role that may give the role of the instance. Look for an instance with `enrol.instances(actor, course)` instead of creating another each time.

To enrol many people from another system, the [HTTP API by reference](/plugin-developers/types/enrolment/#what-you-can-do-today) is better than a plugin.

## Changing and removing

`update_enrolment` suspends an enrolment or changes its period, and `remove_enrolment` ends it, with its role and the memberships of groups it brought. Grades and progress are **never** deleted: they come back if the person is enrolled again. Do the same in your plugin: when somebody leaves a course, keep what they did, and hide it if you must.

## Events

| Event | Fields |
| --- | --- |
| `enrol.enrolment_created` | `enrolment`, `course`, `account`, `instance` |
| `enrol.enrolment_updated` | `enrolment`, `course`, `account`, `status` |
| `enrol.enrolment_removed` | `enrolment`, `course`, `account` |

A person can have several enrolments in one course. Before undoing something because one was removed, ask `takes_part`: they may still be there through another.

The start and the end of a period are moments, not events: nothing is published when an enrolment begins to count.

## See also

[Enrolment methods](/plugin-developers/types/enrolment/) · [Operations of enrolment](/reference/http-api/#enrol) · [Enrolling people, for teachers](/teachers/enrolling-people/)
