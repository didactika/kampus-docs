---
title: Deprecations
description: Taking something out of a plugin without leaving behind those who use it.
sidebar:
  order: 4
---

What a plugin offers is used by people you do not know: an integration calls its routes, a rule waits for its event, a role has its permission. To **deprecate** is to say that something will disappear, while it still works.

## What is public

| Public: changing it breaks somebody | Private: change it when you want |
| --- | --- |
| Routes, with their fields and codes of error | The service and its methods |
| Events and their fields | The tables |
| Permissions, settings, preferences, flags | The components of the client half |
| The name of the plugin, its widget and its settings | The texts |
| Commands | |

## How

1. **Offer the replacement first**, in a minor version. The two work.
2. **Say it.** In the changelog, under *Deprecated*, with what to use instead and in which version it will go. In the `summary` of what is declared, and in the code:

   ```rust
   #[deprecated(since = "1.3.0", note = "use `keep`, which also takes a reminder")]
   ```

3. **Give time.** At least one minor version, and better several months.
4. **Take it away** in a major version, under *Removed*, with what must be done under *Upgrade*.

## Case by case

| What | Without breaking |
| --- | --- |
| A field of an answer | Add the new one and fill both |
| A field of a request | Accept both; the new one wins |
| A route | Leave the old one calling the same method |
| The payload of an event | New fields are added without more. If the meaning changes, publish another event, and both for a while |
| A permission | Declare the new one. Whoever has the old one must keep being able: check either of them until the major version |
| A setting | Read the new one, and the old one if nobody set the new one |

## What Kampus retires for you

When you stop declaring something, Kampus **retires** it: a permission is no longer offered, a job is no longer enqueued, a widget disappears from the pages that had it. Nothing fails and nothing is deleted. If a later version declares it again, everything comes back as it was.

That makes going back easy. It does not excuse you from announcing it: for whoever used it, it just stopped working.

## When Kampus deprecates something you use

It is in the [changelog](/releases/changelog/) of Kampus, under *Deprecated*. Rust warns when it compiles, and since Clippy treats warnings as errors, your tests will tell you. Do not silence it: change to what it recommends, and raise the minimum of `component.kampus`.
