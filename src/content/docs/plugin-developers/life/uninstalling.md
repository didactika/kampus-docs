---
title: Uninstalling
description: What stays and what goes when a plugin is removed, and what a plugin should do to leave cleanly.
sidebar:
  order: 5
---

## What the operator does

1. Takes it out of the build and builds the images again. One that came from [its own repository](/plugin-developers/life/distributing/) goes with a command; for any other, delete its folder and run the repository check with `--fix`.

   ```bash
   docker compose -f tools/plugins/compose.yaml run --rm plugins remove kampus-widget-agenda
   ```

2. Before starting the new image in its roles, runs it once to remove what the plugin left:

   ```bash
   kampus-server uninstall widget_agenda --yes
   ```

The order matters. A component that is still in the build cannot be uninstalled, and one that is installed but missing from the build **stops the start**, so that nobody loses its data without having decided it.

`uninstall` deletes the schema of the plugin, with all its tables, its record and the files of its areas. It is refused if another component requires it. There is no way back other than a [backup](/operators/backup/).

## What happens with the rest

| | |
| --- | --- |
| The pages that had its widget | Are shown without it |
| The courses that had its outline | Use the standard one |
| The activities of its type | Stay in the course, and say that they are not available. If the plugin comes back, so do they, with their settings |
| Its permissions, settings, events and jobs | Are retired |
| Rules that used its actions | Fail, and their history says why |
| Notifications already sent | Stay in the inbox of each person |
| Files in its areas | Are deleted, with their content |

:::note[Status]
Uninstalling does not call your plugin. If it keeps something in another system, offer a [command](/plugin-developers/apis/commands/) that removes it, and say in the `README.md` that it has to be run **before**.
:::

## Trying it without losing anything

To hide a plugin, it does not have to be uninstalled:

- Take its permissions from the roles.
- Take its widget off the pages, or choose another outline.
- If it declares a [flag](/plugin-developers/apis/customisation/#features), turn it off.

The data stays, and everything comes back when it is given again.

## In your plugin

- Declare your foreign keys to the core with `Cascade`. Nothing of the core points to you, so your tables can go without breaking anything.
- Keep nothing outside your schema, your file areas and what the services of Kampus keep for you.
- Say in the `README.md` what is lost when it is uninstalled, and how to take the data out before.
