---
title: Progress
description: Telling Kampus what a person did, and reading how far they are in an activity and in a course.
sidebar:
  order: 13
---

`Progress` answers *how far is this person*: in each activity, from rules that the teacher chooses, and in the course, from criteria. It works the state out whenever something it depends on changes, so nobody presses "recalculate".

## Telling what happened

An activity says what a person did, once it has checked that they may:

```rust
progress.notify_view(module, account).await?;
progress.notify_submission(module, account).await?;
```

Repeating them changes nothing. Grades need no call: progress listens to them.

For a rule of your type, declared in `progress_rules`, say when the person meets it and when they stop:

```rust
progress.report_type_rule(module, account, "quiz.every_attempt", true).await?;
```

You report facts, and never set a state. Whether viewing is enough to be *done* is the decision of the teacher.

## Reading

| Method | Gives |
| --- | --- |
| `state_of(actor, module, account)` | The state on one activity |
| `states_for(actor, course, account)` | The states in a course |
| `course_progress(actor, course, account)` | The progress in the course: its state, when it was completed, and each criterion |
| `progress_report(actor, course, limit, after)` | A page of the report of a course |

The states are `not_started`, `in_progress`, `done`, `done_passed` and `done_failed`. While the grade that a pass depends on is hidden, the person sees `done`: show what the method returns, and do not work it out from the grade.

## Prerequisites

`missing_prerequisites(course, account)` gives the courses a person has yet to complete before this one. Enrolment already asks it when people enrol themselves.

## Events

| Event | Fields |
| --- | --- |
| `progress.activity_changed` | `module`, `course`, `account`, `state` |
| `progress.course_completed`, `progress.course_revoked` | `course`, `account` |

A completed course can be revoked, for example when a grade is corrected. If your plugin gives something when a course is completed, decide what to do when it is taken back.

## In the client

`context.course.progress` has the states of the reader in the course of the page. `isDone(state)` counts `done` and `done_passed`, and `ProgressCard` draws the ring.

## See also

[Operations of progress](/reference/http-api/#progress) · [Progress, for teachers](/teachers/progress/)
