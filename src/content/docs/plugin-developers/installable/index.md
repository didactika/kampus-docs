---
title: Installable plugins
description: Plugins an administrator installs on a running campus from a file, when to write one, and what it can do.
sidebar:
  label: Which kind to choose
  order: 1
---

<!-- covers: buildPlugin -->

An installable plugin is **one file** that an administrator uploads to a campus that is running. Nothing is built again and nobody restarts the server: the administrator reads what the plugin asks to do, accepts it, and it works.

It is made for whoever writes something for campuses they do not operate. You write a small Rust crate, test it on a campus in memory, and pack it with one command.

## Two kinds of plugin

| | Installable | Built with Kampus |
| --- | --- | --- |
| How it arrives | An administrator uploads its package, from **Administration › Plugins** | The operator adds its source to their copy of Kampus and builds it |
| What it may do | Only what it asked for and the administrator accepted | Whatever a module may do |
| What it shows | [Views](/plugin-developers/installable/views/): it says what to show, and the campus draws it | React components of its own |
| Its data | Its own tables, described in its manifest | Tables of its own, and the services of the core |
| If it fails | The call ends, and the campus goes on | It is part of the server |
| What you need | Docker, or Rust | Rust, Node, Docker and a copy of Kampus |
| Types | Widget and local | Widget, outline, activity, local and the adapters |

**Start with an installable plugin.** Choose one that is built with Kampus when you need something from the second column that the first does not have:

- a type of plugin a campus does not install yet, such as an activity or an outline;
- an interface that its views cannot say, such as a drawing board or a player;
- writing in the data of the campus, and not only in yours;
- a port, such as mail or storage.

The chapters after this one, from [plugin types](/plugin-developers/types/) to [the life of a plugin](/plugin-developers/life/versions/), are about that second kind.

If you only want to connect another system, you may need no plugin: see the [HTTP API](/integrators/).

## How it works

A plugin is a [WebAssembly component](https://component-model.bytecodealliance.org/). The campus runs it apart from the server: it has no files, no network and no clock but what the campus gives it, and each call has a limit of time and memory.

1. Somebody opens a page where your widget is.
2. The campus calls your plugin, saying who looks, where and in which language.
3. Your plugin reads its tables and answers a view.
4. The campus checks the view and draws it with its own components, so it has the look of the campus, on any device and in any theme.
5. When the person presses a button of the view, the campus calls your plugin again, and draws what it answers.

Your plugin keeps nothing in memory between two calls. What has to last goes in its tables.

## The types

| Type | Adds | Tutorial |
| --- | --- | --- |
| **Widget** | Something on the pages arranged as a grid: the home of each person, the page of a course | [A widget](/plugin-developers/installable/widget/) |
| **Local** | Pages of its own, and work in the background | [A local plugin](/plugin-developers/installable/local/) |

:::note[Status]
Activities come next. The other types (outline, enrolment, authentication, report, question and theme) have their name kept: a campus that receives one says that it does not run it yet.
:::

## Next

- [Your first installable plugin](/plugin-developers/installable/start/)
- [The interfaces](/reference/plugin-interfaces/), generated from the file the campus reads
