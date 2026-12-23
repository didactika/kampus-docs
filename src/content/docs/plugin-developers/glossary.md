---
title: Glossary
description: The words of this guide, each with its meaning in Kampus and where it is explained.
sidebar:
  order: 90
---

| Word | Meaning |
| --- | --- |
| **Account** | Somebody or something that signs in to a campus: a person, or a service account of an integration. [People](/plugin-developers/apis/people/) |
| **Action** | Of a step: the code that moves data in an upgrade. Of a rule: what it does. [Database](/plugin-developers/apis/database/#moving-data), [customisation](/plugin-developers/apis/customisation/#actions-for-rules) |
| **Activity** | Something people do in a course. A **material** is something they read. [Activity types](/plugin-developers/types/activity/) |
| **Actor** | On whose behalf an operation is done. [Server APIs](/plugin-developers/apis/#who-acts) |
| **Adapter** | The implementation of a port, chosen by its URL. [Adapters](/plugin-developers/types/#adapters) |
| **Area** | Of files: a place where a component keeps files, with its limits and who reads them. [Files](/plugin-developers/apis/files/) |
| **Campus** | An institution, or a part of one, with its people and courses. An account belongs to one |
| **Component** | Anything with a name and a version in the build: module, plugin or adapter. [What a plugin is](/plugin-developers/start/what-is-a-plugin/) |
| **Conformance** | The tests that every plugin of a type, or every adapter of a port, must pass |
| **Core** | The modules of Kampus, that is, everything that is not a plugin or an adapter |
| **Course module** | An activity or a material placed in a section of a course |
| **Descriptor** | The constant `MODULE`, where a component declares what it adds. [Anatomy](/plugin-developers/start/anatomy/#the-descriptor) |
| **Event** | The notice that something happened. A **listener** reacts to it. [Events](/plugin-developers/apis/events/) |
| **Flag** | A feature that a scope turns on or off. [Customisation](/plugin-developers/apis/customisation/#features) |
| **Grid** | The columns and rows where the widgets of a page are placed |
| **Host package** | What the web client offers to plugins: `@kampus/web/host`. [Client side](/plugin-developers/client/) |
| **Job** | Work in the background. A **schedule** starts it regularly. [Jobs](/plugin-developers/apis/jobs/) |
| **Lock** | Of a setting or something customised: a scope prevents those below from changing it |
| **Module** | A component of the core. In `Module`, the type of Rust, also a plugin |
| **Natural key** | What makes two rows the same thing, besides their identifier |
| **Operation** | A route with its method, described for the API. [HTTP routes](/plugin-developers/apis/http/#describing-the-operations) |
| **Origin** | Where a value comes from (a setting, a term), or who put somebody in a group |
| **Outline** | How the content of a course is presented. [Outlines](/plugin-developers/types/outline/) |
| **Page kind** | A page that is arranged with widgets: the home, or that of a course |
| **Permission** | Something that can be done. Roles give it. [Access](/plugin-developers/apis/access/) |
| **Placement** | A widget in its place on a page, with its size and its settings |
| **Plugin** | An extension of a type that the core defines |
| **Port** | What Kampus needs from an infrastructure service, without saying which. [Plugin types](/plugin-developers/types/) |
| **Prefix** | What the names of the schemas of an installation start with: `kmp_` |
| **Principal** | Who can receive permissions. Its identifier is that of the account |
| **Reference** | The identifier that another system gives to a record. [Database](/plugin-developers/apis/database/#identifiers-of-other-systems) |
| **Registry** | The list of components of a build, written by the repository check |
| **Repository check** | The tool that checks the layout, the names and the dependencies. [Code style](/plugin-developers/quality/code-style/#the-repository-check) |
| **Retired** | Something that no component declares any more. It is not offered, and its data stays |
| **Role** | A set of permissions that is given to people in a scope. A **template** says how each new campus starts |
| **Rule** | An automation that a campus writes: when this happens, do that |
| **Scope** | A place: platform, campus, category, course, section, activity or person. [Access](/plugin-developers/apis/access/#scopes) |
| **Service** | The type that keeps the rules of a component, and the only way to its data |
| **Setting** | A value that is configured in a scope. A **preference** is that of a person. [Settings](/plugin-developers/apis/settings/) |
| **Step** | A change of the schema that each installation applies once. [Database](/plugin-developers/apis/database/) |
| **Term** | A word that a campus can change, such as "course" |
| **Theme** | The colours, the type and the shapes of a scope. [Themes](/plugin-developers/client/theming/) |
| **Toast** | The short message that tells the result of an action |
| **Widget** | Something shown on a page arranged as a grid. [Widgets](/plugin-developers/types/widget/) |
