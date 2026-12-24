---
title: Security checklist
description: What to review before publishing a plugin, with the reason and the way to check each point.
sidebar:
  order: 3
---

A plugin runs **inside** the server, with the same access as the core. Nothing isolates it. A mistake of yours is a mistake of the campus that installs it, with the data of its people. Go through this list before each release, reading the code and not from memory.

## Who may

- [ ] Every operation of the service that reads or changes something **checks a permission**, or limits itself to what belongs to the actor.
- [ ] The check is in the **scope where it happens**: that of the course, not that of the campus.
- [ ] What is inside a course is given only to who [enters it](/plugin-developers/apis/courses/#reading), not to everybody who sees it in the catalogue.
- [ ] Methods without an actor (`course(id)`, `submit_activity_grade`) are preceded by a check of yours.
- [ ] A route with a permission uses `caller.acting(…)`, so that an API token does not do more than it carries.
- [ ] A route that no permission guards, for what a person has as themselves, is [closed to tokens](/plugin-developers/apis/http/#who-calls).
- [ ] The actor of the request reaches every check as it came, so that a course [seen as another role](/plugin-developers/quality/seen-as-another-role/) shows only what that role sees.
- [ ] A **list** filters by permission in its query. Nothing is hidden only in the client.
- [ ] What may not be known answers `not_found`, and with the same answer when it does not exist.
- [ ] There is a test with **another person** for each thing that belongs to somebody.

## What comes in

- [ ] Every text has a limit, in characters. Every list too: how many accounts, how many links.
- [ ] No value goes into the text of an SQL query. Only names of tables, from `self.table(…)`.
- [ ] Rich text goes through `sanitise_rich` **on the server**.
- [ ] An address that people write starts with `https://` or `http://`. In a link, `javascript:` runs code.
- [ ] Links to other sites have `rel="noopener noreferrer"`.
- [ ] An owner, a campus or a role never come from the body of the request.
- [ ] Files arrive through a [file area](/plugin-developers/apis/files/), with the types you need and no more.

## Calls to other systems

- [ ] If a person can choose the address, private networks are refused, and redirections too. Otherwise your server reads what only it can reach.
- [ ] There is a limit of time and of size for the answer.
- [ ] The certificate is verified. Never turn it off, not even "for tests".
- [ ] The call is in a job, not inside a transaction.

## Secrets

- [ ] No key, token or password is in the code, in an example or in a test.
- [ ] They come from the configuration of the operator, never from a setting.
- [ ] They do not appear in `Debug`, in an error, in a log or in an event.

## What goes out

- [ ] An answer has only the fields the client needs. Do not serialise the row as it is.
- [ ] A hidden grade, a private field and an invisible group do not get out by another door: a count, a notification, an export, an error.
- [ ] In a CSV file, a cell that starts with `=`, `+`, `-` or `@` is neutralised, or a spreadsheet runs it.
- [ ] Logs have identifiers, not names or emails.

## Personal data

- [ ] There is a [privacy handler](/plugin-developers/apis/privacy/) for each thing you keep about people.
- [ ] You keep nothing you do not use.

## Races and abuse

- [ ] What is read and then written is under a lock, a natural key or a version.
- [ ] What costs a lot, or can be used to guess (a code, a key), has a limit of attempts.

## Dependencies

- [ ] `cargo deny check` and `cargo audit` pass with your plugin inside.
- [ ] Each new dependency is worth it, and is maintained.

## If somebody finds a hole

Say in your `README.md` how to write to you **in private**. Correct it, publish a version, and only then tell the details. Mark it in the changelog under *Security*. For one in Kampus itself, do the same: do not open a public issue, use the private report of [its repository](https://github.com/didactika/kampus/security).
