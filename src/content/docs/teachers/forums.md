---
title: Forums
description: Letting your course talk, giving announcements and asking questions everybody answers.
sidebar:
  order: 6
---

<!-- covers: keepForumInOrder -->

Available since 0.1.0.

Use a **forum** to talk with your course in writing. You add it as [any other activity](/teachers/activities/#adding-content), and in its settings you say what it is for:

| What it is for | What happens in it |
| --- | --- |
| Discussions | Anybody starts one, and everybody answers |
| Announcements | Only teachers write them. In the settings you decide whether they may be answered |
| One single discussion | It opens straight away, with nothing to choose |
| Questions | Teachers ask, and each person reads the answers of the others after giving their own |

Once somebody has written, a forum with several discussions cannot become a single one, nor the other way round.

![A forum with its discussions, one of them kept first and another with messages that are new](../../../assets/guides/en/forum.png)

## Asking a question everybody answers

In a forum of **questions**, whoever has not answered finds only that their answer is pending. Kampus does not tell them how many people have answered, who was the last one or anything else that shows what the others wrote, neither in the list nor in the search. You read every answer from the start. When the forum closes, or you close the question, everybody reads the answers.

## Working in groups

If the activity has separate groups, each group reads its own discussions and those that are for everybody. When you start one you choose the groups it is for: each group gets its own discussion with the same text, so each one answers apart. Without groups, it is for everybody.

## Writing

The text has the same tools as any other text of the course, and a message may have files. You can change or delete your message for some minutes after sending it. Then the message says that it was edited.

Those minutes are decided by the campus, and the category and the course may have others: open the settings of the course and look for **Minutes to change or delete a message**.

To answer one person alone, answer their message and mark **Only for**. That person and those who teach read the answer. Nobody else will know that it exists.

## Limits

Under **More options** in the settings of the forum:

- **Each person starts one discussion only**.
- **Files in each message** and their largest size.
- **Days without messages to close a discussion**: it closes by itself, and opens if somebody who teaches writes in it again.
- **Messages each person may write** in some hours, for those who write without a pause. It does not apply to teachers.

**Closes** ends the forum on a date: people read it but do not write. For a person or a group with another date, grant an [exception](/teachers/activities/#exceptions-for-a-person-or-a-group).

## Keeping it in order

The menu of a discussion lets you **keep it first**, before the others, and **close it**. In a closed discussion people read and only those who may close it write.

You can also change or delete the messages of others from the menu of each one:

- A message you change says that you edited it. **See what it was before** shows its text before each change; only those who moderate the forum see it.
- A message with answers leaves its place, which says that a message was deleted. Without answers, nothing is left of it.
- Deleting the message that starts a discussion deletes the whole discussion.

| Permission | What it allows | Default roles |
| --- | --- | --- |
| `activity_forum.discussion.start` | Start discussions | Administrators, Manager, Course creator, Teacher, Non-editing teacher, Learner |
| `activity_forum.message.answer` | Answer | Administrators, Manager, Course creator, Teacher, Non-editing teacher, Learner |
| `activity_forum.discussion.lead` | Write announcements and questions, and read every answer | Administrators, Manager, Course creator, Teacher, Non-editing teacher |
| `activity_forum.message.answer_privately` | Answer one person alone, and read such answers | Administrators, Manager, Course creator, Teacher, Non-editing teacher |
| `activity_forum.message.manage` | Change and delete the messages of others, and see what they were before | Administrators, Manager, Course creator, Teacher, Non-editing teacher |
| `activity_forum.discussion.pin` | Keep a discussion first | Administrators, Manager, Course creator, Teacher, Non-editing teacher |
| `activity_forum.discussion.close` | Close discussions, and write in closed ones | Administrators, Manager, Course creator, Teacher, Non-editing teacher |
