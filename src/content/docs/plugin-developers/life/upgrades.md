---
title: Upgrades and data
description: What happens when an installation takes a new version of a plugin, and how to change data without losing any.
sidebar:
  order: 2
---

An installation may jump from any of your versions to the last. Nobody goes through the ones in between, so **every step you ever released stays in the plugin**, and Kampus applies those that are missing, in order.

## What happens

`kampus-server upgrade`, or the start of the server when it is configured so:

1. Checks that all the components fit together: names, versions, requirements.
2. Compares the steps of the build with those already applied. If one that was applied has **changed**, it stops.
3. Applies each missing step in its own transaction, with its action.
4. Records the version of each component.
5. Synchronises the declarations. New permissions reach the roles with the values of their templates. What you no longer declare is **retired**: it is not offered, and its data stays.

If a step fails, it is undone, the previous ones stay, and the server does not start. The operator corrects the cause and tries again.

## Changing without breaking

While it is deployed, the old and the new version run together for a while. So a change that removes something takes two versions:

| Version | Does |
| --- | --- |
| 1.1 | Adds the new column and writes both. Reads the new one, or the old one if it is empty |
| 1.2 | Only uses the new one |
| Later | Removes the old one, if it is worth it |

| Change | How |
| --- | --- |
| A new column | `AddColumn`, nullable or with a default |
| Renaming a column | Do not. Add the new one and copy |
| A new rule (`unique`, a check) | First correct the rows that break it, in the action of an earlier step |
| Data that must be worked out | An action if there are thousands of rows, a [job](/plugin-developers/apis/jobs/) if there are millions |

## What is not in the tables

Codes are kept too: in the roles of a campus, in the pages people arranged, in the rules. If you **rename** one, what they had is lost, even though nothing fails:

| Renaming… | Loses |
| --- | --- |
| A permission | What each role had been given |
| A setting | The values that were set |
| The setting of a widget | What was written in each placement |
| The plugin | Everything: for Kampus it is another one |

Choose the names well from the start, and do not change them. To change what one means, make another and [deprecate](/plugin-developers/life/deprecations/) the first.

Do not reduce the range of a setting or remove an option of a choice without thinking about who has it. Values already kept are not checked again, so read them with care: for one that is no longer possible, use the default.

## Going back

An operator can return to the previous build with `kampus-server downgrade --yes`, which applies the `revert` of each newer step. If one has none, nothing is undone, and the command names it. Write `revert` when it loses nothing; leave it empty, and say so in your changelog, when it would.

Actions are not undone: their `revert` must also put the data back.

## Testing an upgrade

The tests install from nothing, and always work. What fails in real life is the **jump**. Before each version with a step:

1. Install the previous version, and make data with it.
2. Put the new one, and run `kampus-server upgrade`.
3. Look at the data, and run `kampus-server history`.
4. If there is a `revert`, go back, and look again.

## See also

[Database and upgrades](/plugin-developers/apis/database/) · [Upgrades, for operators](/operators/upgrades/)
