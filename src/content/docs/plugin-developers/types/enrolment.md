---
title: Enrolment methods
description: How enrolment works today, what a plugin can already do with it, and what is designed.
sidebar:
  order: 20
---

A person takes part in a course through an **enrolment**, and each enrolment comes from a **method** configured in that course.

:::caution[Status]
A plugin **cannot add a method** yet. The three methods live in the core (`kampus-enrol`), and the plugin type is designed only. What follows is what you can use today instead.
:::

| Method | How people come in |
| --- | --- |
| `manual` | Somebody enrols them |
| `self` | They enrol themselves, with a key or with an approval when the course asks for it |
| `system_group` | They belong to a group of the campus, which the enrolment follows |

## What you can do today

**Bring enrolments from another system.** Use the HTTP API with the token of a service account. `PUT /api/v1/enrol/enrolment-instances/{id}/enrolments/by-reference/{system}/{external_id}` enrols a person or updates their period, and repeating it changes nothing. See [integrators](/integrators/calling-the-api/) and the operations of [`enrol`](/reference/http-api/#enrol).

**Enrol by a rule of your own.** Keep the members of a *system group* from your system, and link the courses to it with the `system_group` method. Kampus enrols and unenrols as the group changes.

**React to an enrolment.** Listen to `enrol.enrolment_created` or `enrol.enrolment_removed` ([events](/plugin-developers/apis/events/)).

**Read who takes part.** `Enrol::participants` and `Courses::takes_part` ([enrolment API](/plugin-developers/apis/enrolment/)).

## Next

[Courses and groups](/plugin-developers/apis/courses/), [people and identity](/plugin-developers/apis/people/).
