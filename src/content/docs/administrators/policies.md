---
title: Policies
description: Publishing the terms and notices of your campus in versions, and seeing who has to accept the new one.
sidebar:
  order: 6
---

Available since 0.1.0.

## What a policy is

A policy is a text your campus asks people to accept: the terms of use, the privacy notice. Each one has a code, such as `terms`, a title and a body. The code is unique in the campus, whatever its capital letters.

## Publishing a version

![The dialog of a new policy, with its title and its text](../../../assets/guides/en/policy.png)

**Administration › General › Policies** lists the policies in the version people accept now, and the day it was published.

- **New policy** asks for a title and a text. Kampus makes its code from the title.
- **New version**, beside a policy, starts from the text people accept now, for you to change it.
- **Read** shows the version in force.

**Publish** makes it count at once: everyone is asked to accept it the next time they come in. It cannot be taken back, so read it through first; to correct something, publish another version.

Whoever holds `privacy.policy.manage` in the campus publishes policies. Administrators of a campus and of the platform have it from the start. Versions are numbered 1, 2, 3 and so on. Nothing is edited in place: an old version stays as it was, so you can always show what a person accepted.

You cannot publish a policy without a code, a title and a text.

## What people see

Whoever signs in with a policy still to accept sees it before anything else, and either accepts it or signs out. When you publish a new version, everyone has to accept it again, even if they accepted the one before. Visitors who create an account accept the policies there.

Each person finds the policies they accepted, with the version and the day, in **My account › Privacy**.

Kampus keeps, for every person, which version they accepted and when. It is part of the data they can ask to export, and it is recorded in the audit log together with each new version you publish.
