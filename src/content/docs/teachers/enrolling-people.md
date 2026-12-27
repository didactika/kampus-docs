---
title: Enrolling people
description: The ways into a course, enrolling people by hand, keys and approvals, system groups, groups, and suspending or removing enrolments.
sidebar:
  order: 2
---

<!-- covers: enrolPeople, manageEnrolment -->

Available since 0.1.0.

## Participants

The **Participants** tab of your course has everything about who takes part, in four parts:

![The participants of a course, with the way each one came in, their status and the button to enrol people](../../../assets/guides/en/participants.png)

| Tab | What you do there |
| --- | --- |
| **People** | See who takes part, with their status, their dates and [when each was last in](#when-each-person-was-last-in). **Enrol people** finds people by name and enrols them, until a date if you want. Choose one or several to **Suspend**, **Activate** or **Take out** |
| **Ways in** | Add, change and turn off the ways people come into the course |
| **Requests** | **Approve** or **Reject** those who asked to join. It says how many wait |
| **Groups** | Create the groups and the sets of groups, and say who belongs to each |

You see only the tabs that your role lets you use.

## Ways in

![The ways into a course: enrolled by hand, with a key and with approval](../../../assets/guides/en/ways-in.png)

People take part in your course through its ways in. **Add a way in** asks how people come in:

- **Enrolled by hand**: you enrol people yourself, one or many at once; Kampus says what happened to each one.
- **They enrol themselves**: the page of the course offers it to those who do not take part yet. It can ask for a key, wait for your approval, or both.
- **Members of a system group**: the members of a group of your campus, such as a cohort. Kampus enrols those who join the group and removes those who leave it; you do not enrol or remove them by hand. **Synchronise** does it at once.
- **Open to guests**: people read the course without enrolling. See [below](#guests).

Each one has a name, which people read, and, except for guests, gives a role (learner, for example). It can also have:

| Field | What it does |
| --- | --- |
| **Open from** and **Open until** | People can join only between these dates |
| **Days enrolled** | Enrolments end this many days after they start, unless you give an end |
| **When an enrolment ends** | **Suspend it** (the usual), **Keep it without the role**, or **Take the person out**; grades and progress are always kept |
| **Places** | No more people than this, even when many join at once |
| **Enrolment key** | Asked to whoever enrols |
| **Each request waits for a decision** | People ask to join and you decide |
| **Lets people take part in the course** | Turned off, it stops the participation it gives without deleting anything |

You can only add a way in that gives a role you are allowed to give: a teacher can enrol learners, but not managers. Deleting one removes its enrolments, and the roles and groups they brought; grades and progress are kept.

### Keys

**Keys**, beside a way in people enrol themselves through, sets the key of the whole course and one for each group. Whoever writes the key of a group joins the course and that group. A new key replaces the one before and is not shown again, so write it down before you save it.

### Guests

With **Open to guests**, whoever can see the course reads its content without enrolling, from the date and until the date you set if you want. Guests only read: they cannot hand anything in, belong to no group, and appear in no list, grade or report. If the course also lets people enrol themselves, its page keeps offering it to them.

Turn it off, or delete it, and the course is again only for those who take part. What someone who has not signed in may see is decided by whoever administers the campus, in [access methods](/administrators/accounts/#ways-of-joining-and-signing-in).

## Managing enrolments

**Suspend** an enrolment and **Activate** it later: while it is suspended the person does not take part and loses the role, and nothing is deleted. **Edit** changes its start and its end, and **Take out** removes it. Removing an enrolment never deletes the person's grades or progress, and only takes away what that enrolment gave: a role given by hand, or by another enrolment, stays.

## When each person was last in

**Last visit** says when each person last opened the course or anything in it. If it says that none is recorded since a date, Kampus has counted visits since that day and the person has not come in from then on; what happened before is not known. Guests leave no visits.

You see it if you have `activities.visits.view`; teachers have it from the start, with or without editing. In a course of separate groups you see only the people of your groups, unless you may see all of them. The other participants never see it.

## Groups

In **Groups**, **Create a group** and drag people onto it, or choose **Add people** in the group: find them by name, tick as many as you need and add them together. A group with many members shows the first ones, and **Show all** the rest. **Create a set of groups** gathers several to organise an activity, such as the teams of a project. Only people who take part in the course can be in its groups. [Your course](/teachers/your-course/#groups) explains who sees each one.

The menu of each group and of each set, in its card, changes or deletes it:

- **Change the group** gives it another name, says what it is for, and decides **Who sees the group and its members**: everyone in the course, only its members, each member without the others, or only those who manage the groups. An activity can be done in groups only with those that everyone or their members see.
- **Delete the group** asks first. Its members stay in the course, and so do their work and their grades. Its conversation, its events in the calendar, its joining key and its exceptions are deleted with it, and nobody will meet an [access condition](/teachers/activities/#restricting-access) that asks for that group: change those conditions first. A group whose members did work together cannot be deleted, so that nothing of it is lost.
- **Delete the set** leaves its groups as they are.

While people take part in a published course it cannot go back to draft.
