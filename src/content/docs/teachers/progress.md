---
title: Progress
description: What each activity asks of learners, how Kampus tracks it, and how to decide a state yourself.
sidebar:
  order: 8
---

<!-- covers: configureCourseProgress, setProgressException -->

Available since 0.1.0.

## Where it is

What each activity asks is in [its settings](/teachers/activities/#the-settings-of-an-activity). The **Progress** tab of your course has the rest:

| Tab | What you do there |
| --- | --- |
| **Report** | A table with each person and their state in every activity and in the course. Open a state to decide it yourself, or to go back to what the rules say |
| **Course completion** | The criteria that complete the course, and the courses to complete first |

![The progress of a course, with the state of each person in the course and in each activity](../../../assets/guides/en/progress.png)

In **Report**, **Find a person** looks for a name in the whole course, **Who to show** chooses between those **Taking part**, those **No longer taking part** and **Everyone**, and **Show** leaves only those who **Completed the course** or are **Still in progress**. A long report comes in pages, and the address of the page keeps what you chose.

In a course of separate groups the report has only the people of your groups, and you decide and approve only for them, unless you may see all the groups.

## What an activity asks

For each course module you choose what a learner must do for it to count as done, in any combination:

| Rule | The learner is done when… |
| --- | --- |
| View | they open it |
| Submit | they submit something to it |
| Grade | they receive a grade |
| Pass | they reach the passing grade of its grade record |
| Mark | they mark it done themselves |
| A rule of its type | the activity says so, for rules a type such as a quiz offers, like using every attempt |

A learner is **not started** until they do something, **in progress** while some of what is asked is missing, and **completed** when every rule is met. With a pass rule it ends **passed** or **not passed** by the grade: a failing grade ends it even if other rules are still pending.

Kampus follows each person as they view, submit, mark and receive grades, and the state updates by itself. When you change the rules of a course module, Kampus re-evaluates everyone who had already done something, a few moments later.

## Deciding a state yourself

If the rules do not capture what happened (a paper submission, a retake), set a person's state on a course module and say why. Your decision wins over the rules, with your reason and the date kept, until you remove it; then the state the rules give counts again. Changing the rules never overwrites your decisions.

## What learners see

A learner sees their own states. While the grade a pass rule depends on is hidden, they see that the activity is done, but not whether they passed. You see the outcome.

## Completing the course

In **Course completion**, **Add a criterion** says what completing the course means. Choose whether a person needs **All the criteria** or **Any of the criteria**:

| Criterion | It is met when |
| --- | --- |
| Activity | A course module of the course is done, or passed |
| Grade | A grade of the course reaches a percentage of its range |
| Date | A moment has arrived |
| Duration | The person has taken part in the course for some days without a break |
| Approval | Someone who holds a role in the course, such as a teacher, approves the person |
| Other course | The person completed another course |

Kampus follows the active participants who hold `progress.tracked`, which learners have. Each time something a criterion depends on changes, it checks them again within a few minutes, and it looks at dates and durations once a day. When a person meets the criteria the course is completed for them, with the date, and they are told, unless the course turns off the setting `progress.notify`, which also silences the notices about your decisions. If a criterion stops being met, a grade lowered for instance, the completion is revoked and recorded, unless you turn on **A completion stays even if a criterion stops being met**.

To approve someone, you must hold the role the criterion names in the course. A course cannot require itself, not even through other courses. Changing the criteria keeps the approvals of the criteria that stay the same, and everyone is checked again. You see everyone's progress in the course, each criterion with whether it is met; each learner sees their own.

## Courses required first

A course can require other courses to be completed before someone enrols in it by themselves. A learner who has not completed them is told so when they try; a teacher who enrols someone by hand is not stopped. You see what a course requires and which courses require it. A course cannot require itself, not even through other courses or through its completion criteria.

| Permission | What it allows | Default roles |
| --- | --- | --- |
| `progress.view_own` | See the own progress | Everyone in the course |
| `progress.view_all` | See the progress of everyone | Teachers, non-editing teachers, managers, administrators |
| `progress.mark_own` | Mark an activity done | Learners |
| `progress.exception` | Decide a state with a reason | Teachers, managers, administrators |
| `progress.manage` | Choose what each activity and the course ask | Teachers, managers, administrators |
| `progress.tracked` | Be followed by the progress of the course | Learners |
