---
title: Choices
description: Asking your course one question with options, with or without places, and seeing who chose what.
sidebar:
  order: 5
---

<!-- covers: reviewChoice -->

Available since 0.1.0.

Use a **choice** to ask one question with options: the day of a session, the topic of a project, a place in a workshop. You add it as [any other activity](/teachers/activities/#adding-content), and everything about it is in its settings.

## Preparing it

- **Question**: what you ask, with pictures and files if you need them.
- **Options**: up to 100. Each one has a text and its **places**, which are how many people may choose it; with 0 there is no limit. When an option is full nobody else can choose it, even if two people try at the same moment.
- **Let people choose several options**, and **let people change their answer** or withdraw it while the choice is open.
- **When people see the results**: never, after answering, once the choice closes, or always. Until three people have answered, results without names are not shown, so that nobody can tell what each one chose.
- **Show who chose each option**: everyone who sees the results also sees the names. People are told before they answer who will see their name. You always see them. Once somebody has answered it cannot be turned on: take away the answers first. Turning it off is always possible.
- **Opens** and **Closes**: outside these dates the options are read but nobody answers. For a person or a group with other dates, grant an [exception](/teachers/activities/#exceptions-for-a-person-or-a-group).

You can change the options after people have answered, but not delete one that somebody chose. If you leave fewer places than answers, nobody loses theirs.

To have it count towards the progress of the course, choose **The person submits something** under **Completion**: it is done when the person answers, and undone if they withdraw the answer.

## Reading the answers

The page of the choice shows how many people chose each option. **Names** tells who they are.

![A choice with three days: how many people chose each one, how many places are left and the button that tells their names](../../../assets/guides/en/choice.png)

The tab **Answers** lists the people of the course with what each one chose and when. Search by name, or with **Filters** show only those who chose an option, those who have not answered or a group. **Export** gives you the whole list in a CSV file.

If the activity has separate groups, you read the answers of the groups you may see.

## Answering for others

In **Answers**, mark up to 200 people and press **Answer for them**, or **Remove answers**. You may do it at any time, also once the choice has closed. The places count for you too: if there are not enough for all of them, nothing is saved. Each person sees in the activity that a teacher answered for them.

| Permission | What it allows | Default roles |
| --- | --- | --- |
| `activity_choice.answers.view` | See who chose what, and take the list to a file | Administrators, Manager, Course creator, Teacher, Non-editing teacher |
| `activity_choice.answers.manage` | Answer for others, and remove their answers | Administrators, Manager, Course creator, Teacher |
