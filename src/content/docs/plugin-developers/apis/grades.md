---
title: Grades
description: Declaring grade records, sending the grades of an activity, and reading what a person may see.
sidebar:
  order: 12
---

`Records` keeps the grades of a course: **grade records** (an activity, a manual grade, a total) in a tree of categories, and for each person and record a grade with all its history. Totals are computed on their own.

## Giving the grades of an activity

An activity declares one record for each grade it gives, when its course module is created or changed. Then it sends the grades as they come:

```rust
let record = records
    .declare_activity_record(module, 0, RecordFields::new("Lab report", Decimal::from(10)))
    .await?;

records
    .submit_activity_grade(
        record.id,
        GradeWrite { account, raw: Some(Decimal::from(7)), text: None, feedback: None },
    )
    .await?;
```

- The second argument numbers the grades of one activity, from 0.
- Both can be repeated and change nothing the second time.
- Declaring again updates the title and the range, and leaves what a teacher set: weight, category, hiding.
- Grades are `rust_decimal::Decimal`, never floating point. `0.1 + 0.2` has to be `0.3` in a report.

`submit_activity_grade` **does not check who sends it**: your service already decided that the person may be graded.

If a teacher has overridden or locked a grade, theirs keeps counting, and yours is kept as the raw one. Do not fight it: sending again does not change it.

:::note[Status]
Only course modules give these grades, and [plugins cannot provide activity types yet](/plugin-developers/types/activity/). A plugin that grades something else can create a manual record with `define_record` and write with `set_grades`, both with an actor who holds the permissions.
:::

## Reading grades

| Method | Gives |
| --- | --- |
| `grades_for(actor, course, account)` | The grades of a person **that the actor may see** |
| `tree(actor, course)` | The categories and records, with the hidden ones only for whoever sees them |
| `grader_report(actor, course, limit, after, include_inactive)` | A page of the report, one row for each person |
| `grade_detail(actor, record, account)` | One grade with all its history |
| `activity_grade(module, account)` | What a person has on an activity, for a component that reacts to it |

A teacher may hide a grade, a record or a category until a date. That a grade *exists* is already information: never say "you have a grade you cannot see yet". `grades_for` with the person as the actor leaves them out for you.

`activity_grade` hides nothing. Use it to decide (a condition, a rule), never to show.

## Events

| Event | When |
| --- | --- |
| `records.grade_changed` | A grade changed. Fields: `record`, `course`, `account` |
| `records.overridden` | A teacher overrode one, or took the override back |
| `records.total_changed` | A total was computed again |

They carry no value. Ask for it as the person when you receive them.

## See also

[Operations of records](/reference/http-api/#records) · [Grades, for teachers](/teachers/grades/) · [Progress](/plugin-developers/apis/progress/)
