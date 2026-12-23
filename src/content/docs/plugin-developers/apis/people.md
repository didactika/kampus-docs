---
title: People and identity
description: Accounts, names, profiles, languages and system groups, and what never to show.
sidebar:
  order: 9
---

An **account** belongs to one campus. Its identifier is also its *principal*, the one permissions are given to, so `AccountId` and `PrincipalId` are the same type. `kampus-identity` owns how people sign in, and `kampus-users` what they say about themselves.

## The person of the request

```rust
let account = caller.account()?;
```

## Names

```rust
let names = users.names(&accounts).await?;   // HashMap<AccountId, String>
```

Ask for all of them at once, never one by one. It gives the name each person chose to show, or their username. It checks nothing: it is for people that your plugin has **already decided** the reader may see.

| Method of `Users` | Gives |
| --- | --- |
| `names(&[id])` | The names people go by |
| `profile(actor, account)` | The profile: one's own, or that of others with `identity.account.read` |
| `language_of(account)` | The language they chose, to write to them |
| `named_like(campus, words, limit)` | The people whose name holds some words, for a search |
| `picture(account)` | The file of their picture |

| Method of `Identity` | Gives |
| --- | --- |
| `account(actor, id)` | The account, with its email and status, for whoever may read it |
| `active_people(campus, words, among, limit)` | Those who can sign in now, among some or by username |
| `usernames(&[id])` | Usernames |
| `account_by_reference(actor, campus, reference)` | The account that another system knows by its own identifier |

## Pointing to a person

```rust
ForeignKey {
    columns: &["owner_id"],
    module: Some("identity"),
    table: "account",
    references: &["id"],
    on_delete: OnDelete::Cascade,
}
```

Kampus does not delete the row of an account: it erases what identifies the person and leaves a pseudonym, so that records keep their meaning. So `Cascade` alone does not erase your data. The [privacy handler](/plugin-developers/apis/privacy/) does.

Do not copy names or emails to your tables. They change, and a copy is one more place to erase.

## System groups

A group of the campus gathers people by hand, by a rule over their profiles, or by the synchronisation of a component. To keep one from your own source:

```rust
users.replace_members(group, Origin::Sync, &accounts).await?;
```

It replaces the members of that **origin** only. Those added by hand stay. Everything that follows the group, such as an [enrolment method](/plugin-developers/types/enrolment/), keeps up on its own.

## What not to do

- Do not show an email where a name is enough.
- Do not list the people of a campus to anybody who signed in. What a learner may see is decided by [`Enrol::participants`](/plugin-developers/apis/enrolment/) and by the visibility of the groups.
- Do not keep a password, a token or a second factor. If another system needs a credential of a person, use an API token that they can revoke.

## See also

[Accounts, for administrators](/administrators/accounts/) · [Privacy](/plugin-developers/apis/privacy/)
