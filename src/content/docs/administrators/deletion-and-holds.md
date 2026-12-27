---
title: Privacy requests, holds and retention
description: Answering what people ask about their personal data, deciding about deletions, placing legal holds and saying how long data is kept.
sidebar:
  order: 7
---

<!-- covers: processDeletionRequest -->

Available since 0.1.0.

**Administration › General** has four pages under **Privacy**: **Requests**, [Policies](/administrators/policies/), **Retention** and **Legal holds**.

## The requests

**Requests** lists the copies and deletions of personal data people have asked for, the newest first. Filter them by **Kind** (**Copy of the data**, **Deletion of the account**) and by **State**. Copies need nothing from you: Kampus prepares them and the person downloads theirs. A deletion that waits for a decision says by when it must be answered.

**Request for someone** opens a copy or a deletion for a person who asked for it by another means, such as a letter.

## Deciding about a deletion

![The decision about a deletion, with the reason of the person, what is erased and the field for the reason to reject it](../../../assets/guides/en/deletion-request.png)

**Decide** shows the reason the person gave, what is erased and the legal holds that would keep it waiting. Then:

- **Approve and erase** erases the personal data and closes the account. It cannot be undone.
- **Reject** needs you to write the **Reason to reject it**. The person reads it in their account.

## Who decides

A person asks for the deletion of their data and gives a reason. Whoever holds `privacy.request.approve` in the campus approves or rejects it; administrators of a campus and of the platform have it from the start. Someone who asks for a deletion and may approve it is not made to wait.

You can ask for the deletion of another person's data with `privacy.request.manage`, for example when they asked you in writing; say so in the reason, because it stays on record together with who approved it.

## What happens when you approve

Each part of Kampus erases what only concerns the person. Notifications and personal calendar events are deleted. Grades, progress and the proof of which policies they accepted are kept, because they belong to the academic record; they point to the account, which stays as a tombstone: no username, email or password, and a made-up name. The person cannot sign in again. Everything is audited: the request, who approved it and the erasure.

Rejecting a request changes none of the data, and the person may ask again.

## Legal holds

**Place a hold** says what it covers, one person or the whole campus, the reason and, if you want, **Until** when it lasts; left empty, it lasts until you **Release** it. You need `privacy.hold.manage`. The list keeps the holds that are over, as **Ended** or **Released**. While a hold is active, a deletion that was approved waits and shows as held; it goes on by itself when you release the hold or its date passes. Holds do not stop people from asking, nor you from approving: they only stop the erasure.

## How long kept data stays

Grades, progress and the proof of acceptance are kept after an account is deleted. **Retention** lists each kind of data the campus must keep. With `privacy.retention.manage` you write for how many days and **Save**; left empty, the data is kept without limit. When the days after the deletion have passed, a daily job purges that data for good, unless a legal hold covers the account, in which case it waits for the hold to end. Each purge is audited and never repeats.

## Who opened what, and for how long

Kampus keeps when each person opened each course and activity, so that whoever teaches knows who needs help. It is one line for each day, with the first time, the last and how many, and nothing of what the person read or did there. It is seen only by those who have `activities.visits.view`, in their own courses.

In **Administration › Courses › Activities**, **Keep visits for** says for how many days: a year from the start, and with 0 they are kept until the account is deleted. A daily job deletes the older ones; only the last time each person was in a course stays, while they still take part in it. Visits are in the copy of their data a person asks for, and deleting the account deletes them all at once. If your privacy policy tells what the campus keeps, say it there.
