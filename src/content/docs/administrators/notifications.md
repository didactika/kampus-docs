---
title: Notifications
description: What the people of your campus receive by email and push, the texts they read, and what they may change.
sidebar:
  order: 8
---

Available since 0.1.0.

Everything on this page is in **Administration › General › Notifications**, except who may write to whom, which is in the settings **Notifications and messages**, in the same group.

## Channels

Every kind of notification can reach people in their inbox, by email and as a push notification on the browsers and phones they allow. Each kind comes with the channels its module chose, and people change them channel by channel. Required kinds always reach the inbox.

## Defaults of the campus

**What people receive** is a table with a row for each kind and a column for each channel. With `notify.defaults.manage` you turn each one on or off, for instance grades by email. People who did not choose otherwise get your default. With the lock beside it, it applies to everyone and nobody can change it, which is how you make a channel compulsory or forbid one. A kind that is always sent says so.

## Texts

In **Words of the notifications**, with `notify.template.manage`, choose a kind, a channel and a language, and write the subject and the text. The page says whether what is sent is **Written by the campus** or **As it comes**. **Save the text** sends yours from then on, and **Go back to the text as it comes** deletes it.

Write `{{summary}}` for the description of the kind and the name of a field of the notification, such as `{{course}}`, for its value. A person receives the text in their language, or in English when there is none in theirs, and the description of the kind when there is no text at all.

## How a mail looks

![The preview of a mail, with the colour and the name of the campus at its head and a button to open the campus](../../../assets/guides/en/mail-preview.png)

**Preview** shows the mail as people receive it, with what you have written, even before you save it. Every mail of the campus carries its brand: the colours of its theme, and its logo or its name at the head. You change them in **Appearance › Theme**; see [the theme](/administrators/customisation/#theme).

## Messages

Two settings of the campus decide how people write to each other. Both need `notify.defaults.manage`.

| Setting | Values | Default |
| --- | --- | --- |
| `notify.messaging` | `course`: people who take part in a course together; `campus`: anyone of the campus; `nobody` | `course` |
| `notify.message_retention_days` | Days a message is kept before it is removed, from 0 to 3650; 0 keeps messages until everyone in the conversation has deleted them | `0` |

Whoever holds `notify.message.anyone` writes to anyone of the campus, whatever `notify.messaging` says. The administrator roles have it. Each night Kampus removes the messages everyone deleted and those older than the campus keeps.

## Delivery

Email and push go out a few moments after what caused them, never while the person who caused it waits. If sending fails, Kampus tries again later, waiting longer each time, and gives up after five attempts. Someone without an email address, or without a browser or phone allowed, is skipped on that channel. Until the operator configures how mail and push are sent, the server writes them to its log instead.
