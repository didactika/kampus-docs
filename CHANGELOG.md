# Changelog

All notable changes to the Kampus documentation are recorded here, following [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). The documentation is versioned with Kampus.

## [Unreleased]

### Changed

- The guides of activities, grades and progress tell what a teacher reads and changes in a course of separate groups, in English and Spanish; and for plugin developers, a miniature is asked for with the type of its file.
- New guides of forums: for teachers, what each kind is for, groups, limits and how the discussions are kept in order; for learners, how to find what is new, start a discussion and answer, in English and Spanish.
- The guide of enrolling people tells how the groups and the sets of a course are changed and deleted, and what goes with them, in English and Spanish.
- New guides of surveys: for teachers, the questions, those asked only to some, answers without names, the results and the reminders; for learners, how to answer one and what is kept of them, in English and Spanish.
- The Spanish guides call a file *archivo* everywhere, as the client does.
- Converting a plugin: what the package of a function has, how to ask how something of Kampus is called and what to do with what has no equal, in English and Spanish.
- Converting a plugin: the functions that the converter writes are also to be read against the original, and why some stop, in English and Spanish.
- For plugin developers: what works in the browser of a type of activity comes with `next/dynamic`, as the poll of the tutorial does now; what a type hears when its settings change, and the texts of what it refuses.
- New guides of choices: for teachers, how one is prepared, who chose what and how to answer for others; for learners, how to answer one, in English and Spanish.
- The guides follow the way through the client: the bar, My courses, the tabs and the index of a course, the edit mode on the page of the course, the settings of an activity in the activity and the administration in tabs, in English and Spanish.
- For plugin developers: the pages of its own of a type of activity, and what the host gives of the courses and the dates of a person.
- New guide for teachers of folders, links and labels, and how a file is offered; those of learners and administrators tell how a folder is taken whole, how a link opens and which sites a campus lets in its pages, in English and Spanish. Starting an activity again is told with its button.
- For plugin developers: a type of activity says what its tables hold, files among them, and Kampus copies them, starts them again and takes them to another campus. The poll of the tutorial does so.
- For plugin developers: what a type of activity does at each moment of the life of a course module, the grades it declares, the text of a teacher with files, lists in its settings, the list of the activities of a course and the kit that tests it all. The poll of the tutorial starts again and goes to another course with its votes.
- The guide of activities tells how pictures and files go in a page, what a copy takes with it and what starting an activity again does, in English and Spanish.
- The guides tell how a course or a category is seen as another role, and how the second factors somebody lost are taken away, in English and Spanish.
- For plugin developers, a page tells what a plugin does so that a course seen as another role shows what that role sees and changes nothing.
- The guide of plugin developers follows what a plugin can do now: its own service from the context, the cache, `Module::EMPTY`, changing data, forms and uploads with the host of the client, npm packages and icons of its own, the words of a campus, the options an adapter declares, and uninstalling, which removes its files.
- Distributing a plugin: its own repository with the plugin at the root, and the command that brings, updates and removes it, step by step to the running site.
- The guides of enrolling, grades, progress and joining a course tell how a course is opened to guests, how several people are added to a group, and how the lists of a course of any size are searched and filtered, in English and Spanish.
- The guide of customisation tells how the languages of a campus are installed and which one is the default, in English and Spanish.
- The guides tell what the client does now: a second factor set up while signing in, what happens when an enrolment ends, chosen in each way into a course, and a category of grades deleted once its records have moved to the one above. They no longer say that "view as" is offered through the API, which has no way to start it yet, in English and Spanish.
- The guide of courses tells how an activity is opened, what its padlock means and how to go to the next one, and the guide of activities that a whole section takes access conditions, in English and Spanish.
- The guides for learners, teachers and administrators follow the screens of today, in English and Spanish, with the names of the buttons as each language shows them: the account (email, linked accounts, tokens, privacy), signing up and signing in with a provider, the policies accepted when coming in, joining a course from its page, participants and their keys, grades with words and letters, privacy and access methods in the administration.
- The guides of the calendar, messages, notifications, the courses of a teacher and the administration describe the web client as it is: where each thing is, what its buttons do, page templates, the catalogue and the settings pages, in English and Spanish.
- The platform developer guides follow the core of today: the descriptor, plugin types, ports, page grids and the web client. What the core shares with plugins is explained once, in the plugin developer guide.
- The check of links takes seconds instead of minutes, and the coverage reads the guides of subfolders.
- The documentation is free software under the GNU Affero General Public License, version 3 or later, like Kampus, and every source file carries the standard Kampus header.

### Added

- For plugin developers, a chapter of installable plugins in English and Spanish: which kind of plugin to choose, the first one from an empty folder to a campus, a tutorial of a widget and another of a local plugin with their complete plugins in `samples/`, the manifest, views, what a plugin may ask of the campus, tests, signing and publishing, and limits. The reference has the interfaces of installable plugins, generated from the file the campus reads.
- For plugin developers, how a Moodle plugin is converted with `moodle2kampus`: what it becomes, how its report is read, how the functions it leaves are finished by hand or with an assistant, and how the result gets to a campus, in English and Spanish.
- A guide of plugins for administrators: whose plugins the campus accepts, installing one from a file, what it asks to do and its risk, updating it, disabling it, and removing it with what it keeps, in English and Spanish.
- Plugin types: activities, with the page they have in the client, and local plugins. A tutorial builds a poll, with its complete plugin in `samples/`.
- Reference pages of what modules declare and had no page: widgets, outlines, kinds of page, menus, types of activity, access conditions, rules of progress, actions of rules, adapters with their options, file areas, personal data and commands.
- A guide of grading for administrators: scales, letters and how grades are shown.
- Screenshots of the main screens in those guides, in English and Spanish, with invented people and a tool that takes them again (`tools/guide-screenshots.mjs`).
- The guide of plugin developers, in chapters: a first plugin in half an hour; tutorials of a widget, a plugin with its own data, an outline and an adapter; a page for each plugin type and port; the server APIs; the client half; quality checklists; versions, upgrades, distribution, deprecations and removal; contributing; and a glossary.
- The complete plugins of the tutorials in `samples/`, compiled and tested with this version of Kampus. The guides show their files instead of copies.
- Reference pages generated from Kampus: every operation of the HTTP API, the components of the design system with their props, and the icons.
- Guides of the home and the catalogue for learners, and of the administration for administrators; and in Spanish, files, grades and progress, the people and rules of a course, and settings and activity.
- The operator guide: installing with Docker Compose (one server, HTTPS with Caddy) and on Kubernetes with the Helm chart, backup and restore, and monitoring (health, metrics, logs and alerts); the proxies whose address Kampus believes, and the variables of the web client.
- Connections for platform developers: never hold one while calling another service, and the `_in` variants that pass it on.
- A reference section generated from the declarations of every module: permissions with the roles that grant them, settings, features and terms, events, notifications and jobs.
- Guides of grades and progress and of files for learners; people, settings and rules of a course for teachers; settings, background tasks, deliveries and the audit log for administrators; the language of the interface and the help of each screen.
- Checks in CI: headers, the coverage of every available use case by the guides of its roles, the build and the internal links.

- Database connections for operators: the pool of each process, sizing `max_connections`, and which PgBouncer modes Kampus works with.
- Profiles, preferences and changing the email for learners; system groups and the users permissions for administrators.
- Commands of components, for platform developers and operators.
- Installing Kampus and the configuration file, section by section, for operators.
- The version file of each component and the organisation of tests, in the module layout guide.
- The version file of the platform, for platform developers and operators.
- Components with versions: names and folders, the manifest, the registry, install actions, going back and uninstalling, for platform developers; the component commands and history for operators.
- The layout of every kind of crate (foundation, port, adapter, server, module), with the folder map of each crate, in the module layout guide.
- Module layout guide for platform developers: the descriptor the server reads, the folders of a module crate, how to add a module (also from outside the repository) and a new kind of contribution; plugin developers are pointed to it.
- Identity providers and their linking policies for administrators, and signing in with your organisation for learners.
- Second factors and access recovery in the account guide for learners, and requiring a second factor for a role in the roles guide for administrators.
- Accounts guide for administrators (statuses, invitations, suspension, deletion with its grace period, service accounts, identity permissions and the default policy), the account guide for learners, and the API tokens guide for integrators.
- Roles and permissions guide for administrators: the default roles, the access permissions, how a check is decided, allowances, safety rules and "view as".
- The development server and the content layer watch files by polling, so new and edited pages show up without a restart under Docker on Windows.
- Adapters as sub-plugins of their port, how to add one (also from outside the repository), and the storage and cache variables for operators.
- Database schema guide for platform developers: the neutral schema, the linter, upgrades, error classes and capabilities.
- Infrastructure ports for platform developers: storage and cache, their adapters and conformance suites, and the services Compose starts for them.
- Running Kampus with Docker Compose, the commands of `kampus-server`, the new configuration variables, the file header and the licence.
- The documentation site, with the look of Didactika's documentation, in English and Spanish, served with Docker at http://localhost:8096.
- One guide per audience: learners, teachers, administrators, operators, integrators, plugin developers and platform developers, with the use cases of each audience and their status, synchronised from the Kampus specification.
- Operator guide: infrastructure, configuration and upgrades from any supported release in one run.
- Platform developer guides: getting started, conventions (file headers, documentation comments, branches, commits), versions and changelog, architecture.
- The changelog of Kampus and its versions and support.
