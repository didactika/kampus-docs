---
title: Plugins
description: Installing a plugin from a file, deciding what it may do, updating it, disabling it and removing it with what it keeps.
sidebar:
  order: 10
---

<!-- covers: installPlugin, managePlugin -->

Available since 0.1.0.

A plugin adds something to the campus: a widget for the pages, some pages of its own, a type of activity. **Administration › Plugins › All plugins** lists all of them, by type:

| Origin | What it is |
| --- | --- |
| **Included in the campus** | Came with this version of Kampus. It is updated with it, and here it is only looked at |
| **Installed from a package** | Somebody installed it here from a file, and it is updated, disabled and removed here |

Search a plugin by its name, or show only those of a type, a state or an origin. The ones that need you are at the top: a version that waits for your decision, one that was disabled because it kept failing, one the campus cannot start. The first page of the administration tells you too.

These pages are for whoever manages plugins, with `plugins.manage`, in every campus of the installation, because a plugin runs in all of them.

## Decide whose plugins you accept

Whoever makes plugins signs their packages. The campus takes a package only from the publishers you accept, and checks that nobody has changed it since it was signed.

1. Get the **name** and the **public key** of the publisher by a means you trust, such as its official website. A key that came in the same message as the package proves nothing.
2. In **Administration › Plugins › Publishers**, choose **Accept a publisher**, and write both.

If you remove a publisher, its plugins that are installed keep running, but the campus takes no new package of theirs.

An unsigned package is refused. The setting **Accept unsigned packages** changes that, and is only for a campus where plugins are being developed.

## Install a plugin

1. In **Administration › Plugins › All plugins**, choose **Install a plugin** and drop its `.kplugin` file, or choose it.
2. The campus checks the package before anything of it runs. If it refuses it, it says why, with a detail for whoever makes the plugin.
3. Read **What it asks to do**. Nothing is installed yet.
4. Choose **Accept and install**, or **Discard this version**.

Accepting asks for your password again when you signed in some time ago.

### What it asks to do

A plugin does only what it asked for and you accepted. It is accepted whole: if something does not convince you, discard it and ask its publisher. What has more risk comes first, with the reason the publisher gives:

| It asks to | What it means | Risk |
| --- | --- | --- |
| **Exchange data with** a site | It may send there anything it can read. Accept it only if you trust that service | High |
| **Read names of people** | The names that whoever uses it can see. They are personal data | High |
| **Learn what happens in the campus** | It is told of some things that happen, such as an enrolment, with the people in them | Medium |
| **Read courses** | The courses that whoever uses it can see | Medium |
| **Keep files** | Its own files, which it shows to whoever sees its pages | Medium |
| **Keep its own data** | Its own tables, apart from the data of the campus | Low |
| **Record what happens in it** | What it records is in the [activity log](/administrators/settings-and-activity/#activity-log) | Low |
| **Work in the background** | It does tasks without anybody asking for them | Low |

A plugin never sees more than the person who is using it, and never a password. It cannot change the data of the campus.

### After you install it

- A **widget** can be added to the pages by whoever arranges them, as any other. See [customisation](/administrators/customisation/).
- A plugin with **pages** lists their addresses on its own page. Add them to a menu of the campus to have them at hand.
- Its **permissions** are in the page of each role. Review who has them. See [roles and permissions](/administrators/roles-and-permissions/).
- Its **settings** open from its page.

## Update a plugin

In the menu of the plugin, choose **Upload a new version** and drop the new package. It is reviewed as when you installed it, and what it asks for that the version before did not is marked as **New**. The version before goes on until you accept.

What the plugin kept passes to the new version. If its data cannot be prepared, everything stays as it was. An older version, or one of another publisher, is refused.

## Disable it

**Disable** stops a plugin at once: its widgets, its pages and its work in the background. What it keeps stays, with its settings and its permissions, and it goes on from there when you choose **Enable**. Use it when you doubt about a plugin or want to rest it for some time.

A plugin that keeps failing is disabled by itself, and whoever manages plugins is told. Look at the **Failures** tab of its page before you enable it again: it has what went wrong in the last 30 days, which its publisher will ask you for.

## Remove it

**Remove** deletes the plugin with all that it keeps, and it cannot be undone. The campus tells you first how much data and how many files will be lost, and asks you to write the name of the plugin.

- Its data goes at once, and its files with the next cleaning.
- Where one of its widgets or activities was, the page says that it is not available. The rest of the page goes on.
- The [activity log](/administrators/settings-and-activity/#activity-log) keeps who installed it and who removed it.

If you only want to stop it, disable it.

## The personal data a plugin keeps

What a plugin keeps about a person belongs to that person, as the rest of their data does. When somebody [asks for their data or for their account to be deleted](/administrators/deletion-and-holds/), what the plugins keep about them is included, also in a plugin that is disabled.
