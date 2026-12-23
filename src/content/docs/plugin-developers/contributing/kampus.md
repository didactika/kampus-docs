---
title: Contributing to Kampus
description: Proposing something for the core, reporting a problem, and getting a change merged.
sidebar:
  order: 1
---

Plugins depend on what the core offers. When something is missing, everybody gains if it is added to the core, instead of each plugin going around it.

## When something is missing

A plugin needs what Kampus does not give: a method in a service, a component in the host, an event, an extension point. Open an [issue](https://github.com/didactika/kampus/issues) with:

1. **What you are building**, in two sentences. The need matters more than the solution.
2. **What is missing**, and what you tried.
3. **What you propose**, if you have an idea: the signature, the field, the event.

A real plugin that waits for it is the best argument. What is asked "in case it is useful" is seldom done.

Some gaps are known. Those that this guide marks as **Status** do not need to be reported, but it helps to say that you need one and for what.

## When something fails

Say the version (`kampus-server --version`), what you did, what you expected and what happened, with the `request_id` if there is one. If a test shows it, half of the work is done.

A security hole is **not** reported in an issue. Use the [private report](https://github.com/didactika/kampus/security) of the repository.

## Changing the core

The guides of the [platform developers](/platform-developers/) explain how the core is made. In short:

1. For something that is not small, agree on it first in an issue.
2. Cut a branch from the release branch, such as `feat/<module>` or `fix/<topic>`.
3. One change for each pull request, with its test, its documentation and its line in `CHANGELOG.md`.
4. The checks run on their own. Run them [before](/platform-developers/getting-started/#quality-gates), and it will be faster.
5. Somebody reviews it. The review is about the code, and not about you.

What is contributed goes under the licence of Kampus, the AGPL version 3 or later.

### What is taken care of

- That it is for **many**. What is for one institution belongs in a plugin.
- That it **breaks nothing**: what is public is only added to, or [deprecated](/plugin-developers/life/deprecations/).
- That it keeps the [style](/plugin-developers/quality/code-style/) and has its test.

## A plugin that wants to live in Kampus

The plugins of the repository are those that nearly every campus needs. If yours is one, open an issue before moving it: once inside, it is kept by everybody, follows the version of Kampus, and needs its texts in every language of the repository.
