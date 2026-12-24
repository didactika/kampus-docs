---
title: What a plugin is
description: What plugins add, how they relate to modules and adapters, and which kind you need.
sidebar:
  order: 1
---

<!-- covers: buildPlugin -->

Kampus is made of **components**. Each has a name, a version, a maturity and the releases of Kampus it works with, and the server checks all of them before it starts. There are three kinds:

| Component | What it is | Examples |
| --- | --- | --- |
| **Module** | A part of the core that owns an area of learning or of the platform: its tables, its rules, its routes | `courses`, `records`, `calendar`, `notify` |
| **Plugin** | An extension of a **type** that the core defines. Many plugins of a type work side by side | `widget_text`, `outline_sections`, `activity_poll` |
| **Adapter** | The implementation of a **port**, an infrastructure service that Kampus uses without knowing its brand. The operator chooses one by its URL | `mail_smtp`, `storage_opendal` |

As a developer outside the core you write plugins and adapters. This guide calls both *plugins* when the difference does not matter.

:::note
This chapter and those after it are about plugins that are **built with Kampus**. To write one that an administrator uploads to a running campus, go to [installable plugins](/plugin-developers/installable/), which also tells which kind to choose.
:::

## How a plugin plugs in

Kampus never discovers a plugin by running it. A plugin **declares** what it adds in constants the server reads: one `Module` descriptor for a plugin, one `ADAPTER` registration for an adapter. From those declarations the server creates its tables, registers its permissions and settings, lists its widget in the editor of pages, mounts its routes and runs its jobs.

This has three consequences worth knowing from the start:

- **Nothing is hidden.** What a plugin adds can be read in a handful of constants, and the [reference](/reference/) lists it for every module of the build.
- **Mistakes stop early.** A widget that does not fit the grid, a table without a key or a permission with a wrong name fails a test or the start of the server, not a page a person is using.
- **Removing is safe.** What a plugin declared and no longer exists is *retired*: a page that held its widget simply shows without it.

## The two halves

Plugins with something to show have two halves in one folder:

| Half | Language | Runs in | Does |
| --- | --- | --- | --- |
| Server | Rust, a crate | `kampus-server` | Declares the plugin and, when it has data or rules of its own, keeps them |
| Client | TypeScript and React, an npm package in `web/` | The web client: on its server, and in the browser for the parts that react to the person | Renders it, with the design system |

They never call each other directly. The client half asks the **HTTP API**, like any other client, with the session of the person. So the server half is the only place where permissions are checked, and it must check every one.

## What a plugin may depend on

- The crates of the **core modules**, through their public services, never their tables.
- The crate of its **type** (`kampus-widget`, `kampus-outline`, `kampus-activity`, `kampus-local`) or of its **port** (`kampus-mail`…).
- In the client: `@kampus/ui`, `@kampus/sdk`, `@kampus/web/host`, MUI's components, React, and the packages it [brings](/plugin-developers/client/#packages-of-your-own).

A plugin never depends on another plugin. When two plugins need the same thing, it belongs in the core: [propose it](/plugin-developers/contributing/kampus/). The [repository check](/plugin-developers/quality/code-style/#the-repository-check) refuses anything else.

## Which one do I need?

| You want to… | Build |
| --- | --- |
| Show something on the home of people or on the page of a course | A [widget](/plugin-developers/types/widget/) |
| Keep data of your own, with an API, jobs or notifications | A widget with [data](/plugin-developers/tutorials/plugin-with-data/): a widget may declare everything a module can |
| Add something people do or read in a course: a poll, a quiz, a glossary | An [activity](/plugin-developers/types/activity/) |
| Present the sections and activities of a course differently | An [outline](/plugin-developers/types/outline/) |
| Exchange data with another system, run a task every night or add an action to the rules, with nothing to show | A [local plugin](/plugin-developers/types/local/) |
| Send mail through a service without SMTP | A [mail adapter](/plugin-developers/types/mail/) |
| Keep files in a store that is neither a disk nor S3 | A [storage adapter](/plugin-developers/types/storage/) |
| Use another shared cache, push service or malware scanner | An adapter of its [port](/plugin-developers/types/) |
| Connect another system that calls Kampus | No plugin: the [HTTP API](/integrators/) with a token |
| Change words, colours, menus, fields or simple automations | No plugin: [customisation](/administrators/customisation/) |

The last two rows matter. A plugin is code that somebody has to update; when the API or the customisation of a campus is enough, prefer it.

## Next

- [What you need](/plugin-developers/start/environment/)
- [Your first plugin](/plugin-developers/start/first-plugin/)
- [Anatomy of a plugin](/plugin-developers/start/anatomy/)
