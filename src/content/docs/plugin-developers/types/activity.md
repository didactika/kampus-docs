---
title: Activity types
description: The contract of a type of activity, something people do or read in a course, from its declaration to its page.
sidebar:
  order: 3
---

An **activity type** is something a course holds: a poll, a quiz, an assignment, a page to read. A teacher adds a **course module** of the type to a section and gives it a title, its settings, its visibility and its access conditions. The person who opens it gets a page of its own.

Kampus brings two materials, a page of text (`activities.page`) and a file (`activities.file`). Every other type is a plugin of this kind, in `crates/activity/plugins/<name>`. The tutorial [an activity](/plugin-developers/tutorials/activity/) builds one from the first file to the votes of a class.

## Who does what

| Kampus | Your plugin |
| --- | --- |
| Creates, moves, copies, hides, restores and deletes the course modules, with their title and place | Says which settings each one keeps |
| Copies them, starts them again, deletes them and takes them to another course, in one transaction each | Says what happens then to what it keeps in tables of its own |
| Keeps the pictures and files a teacher puts in a text | Names the setting of that text |
| Lists the type in the course editor, and draws a field per setting | Gives the name, the icon and the texts of the settings |
| Gives the page: the head and the tabs of the course, the index, the title, its settings, the dates and limits, what a person still needs to enter, the completion, the previous and the next | Draws what is inside: its **view** |
| Notes that the page was opened, and keeps the progress | Says when a person submitted, or met a rule of its own |
| Keeps the grade book, with a record for each grade your type declares, and the calendar | Sends the grades |

So a type that only shows something, such as a video of a service or a drawing, is a declaration and a view. One that keeps what people do adds tables, a service and routes.

## The declaration

A plugin declares **one** type, with the name of the plugin as its code:

```rust
pub const ACTIVITY_TYPES: &[ActivityTypeDeclaration] = &[ActivityTypeDeclaration {
    code: "activity_poll",
    kind: ActivityKind::Activity,
    summary: "A question with options, each person votes once",
    icon: "activity_poll.ballot",
    features: &[feature::COPY, feature::SUBMISSIONS],
    settings: &[ActivitySetting {
        key: "question",
        kind: ValueKind::Text { max: 200, default: "" },
    }],
    ..ActivityTypeDeclaration::EMPTY
}];
```

| Field | Meaning |
| --- | --- |
| `code` | The name of the plugin |
| `kind` | `Activity`, something people do, or `Material`, something they read |
| `summary` | What it is, in English, for the reference and the operator |
| `icon` | An [icon](/reference/icons/) of the client, or `<plugin>.<icon>` for [one you bring](/plugin-developers/client/icons/#an-icon-of-your-own) |
| `features` | What it supports, below. Kampus offers only what is listed |
| `settings` | What each course module of the type keeps, checked by its kind |
| `grades` | The grades it gives, below |
| `hooks` | What it does at [each moment](#the-life-of-a-course-module) of the life of a course module |
| `summarise` | What it tells in [the list of the activities](#the-list-of-the-activities) of a course |

End the declaration with `..ActivityTypeDeclaration::EMPTY`: it gives what you do not name, and your type goes on compiling when Kampus adds something.

### Features

| Feature | What Kampus does with it |
| --- | --- |
| `COPY` | A teacher may copy it |
| `EXCEPTIONS` | A teacher may give a person or a group other dates and limits |
| `SUBMISSIONS` | *Handed in* is one of the things that complete it |
| `GRADING` | It has records in the grade book, and *graded* and *passed* complete it |
| `GROUPS` | A teacher chooses how groups work: none, separate or visible |
| `FILES` | It has the file of a material |
| `INLINE` | Its first setting of kind `Content` is shown in the content of the course, and it has no page |

### Settings

The kinds are those of every [setting](/plugin-developers/apis/settings/), and these are particular to activities:

- A `Text` of more than 200 characters is written in several lines, and a shorter one on one.
- `ValueKind::Content { max }` keeps the text of a teacher, with headings, tables, pictures and files. Kampus cleans it, keeps its files with the course module, copies them with it and lets go of those taken out of the text. Show it with `Content` of the host, which asks for the links of all its files at once. There is nothing else to write.
- `ValueKind::RichText { max }` keeps text with format, without files. Show it with `RichText`.
- `ValueKind::Rows { max, fields }` keeps a list, such as the options of a question. The editor lets the teacher add, order and remove rows. Each row has an `id` that never changes, so what a person chose points to it and not to its words or its place.
- `ValueKind::Decimal` keeps a number with two decimals, such as a grade, and `ValueKind::Instant` a date with its time.
- The names `opens_at`, `due_at`, `cutoff_at` and `closes_at` are instants, and `time_limit_seconds` and `attempts` whole numbers where 0 is without a limit. They mean what they say to the rest of Kampus: the calendar shows them, a teacher can give a person or a group [others](/plugin-developers/apis/courses/), and the page tells each person their own.

The texts are in `web/strings`: `activity_poll.name` is what a teacher picks, `activity_poll.about` explains it, and each setting has `activity_poll.setting.<key>` and, when it needs one, `activity_poll.setting.<key>.hint`. When a hook refuses a change with the code `activity_poll.votes_kept`, the teacher reads `activity_poll.refused.votes_kept`; if the error names the field `settings.<key>`, also under that setting.

### Grades

A type with `GRADING` names each grade it gives, with the settings that hold its highest grade and the one that passes:

```rust
grades: &[GradeItemDeclaration { number: 0, name: None, max: "grade_max", pass: Some("grade_pass") }],
```

Kampus adds the record with the course module, names it after its title and changes it when the settings change. Your service only sends the grades of people.

## The life of a course module

What your type keeps in its settings needs nothing: Kampus copies it, takes it out and brings it in. What it keeps in **tables of its own** takes part through `hooks`:

| Hook | When | What yours does |
| --- | --- | --- |
| `created` | One was added, by hand, by a copy or by an import | Makes the rows it needs |
| `updated` | Its title or its settings changed | Follows them, or refuses what people did not allow; `before` has the settings as they were |
| `copied` | One was copied | Copies what the teacher prepared, never what people did |
| `reset` | A teacher starts it again | Deletes what people did |
| `deleted` | It is about to be removed for good | What a foreign key does not reach |
| `export` | It is taken to another course or campus | Gives what teachers prepared as JSON |
| `import` | It is brought in | Makes the rows from that JSON |
| `people` | After those two, when the people go too | Two functions, `export` and `import`, that give and bring in what people did, a part at a time |

Each one receives the connection of the transaction, `conn`. Do everything on it: if you answer an error, the whole change is undone, and nobody is left with half a copy.

In an export, people, groups, files and other course modules are named by their identifiers. On the way in, ask `identities` what each one is in the new place. What is not there did not come, so leave it out. `format` is the version of your JSON: raise it when an older version of your plugin could not read it, and Kampus refuses what is too new.

### Tables of its own

You seldom write those hooks. Say which tables go with a course module and what their columns hold, in a `KeptRows` of `kampus_activity::rows`, and name its functions in the declaration: `copied: Some(|copy| KEPT.copied(copy))`, the same for `created`, `updated`, `reset`, `export` and `import`, and `people` with `export_people` and `import_people`. The tutorial has [the one of a poll](/plugin-developers/tutorials/activity/#6-the-life-of-a-poll).

| Part | What it says |
| --- | --- |
| `by` | The column with the course module, or with the row of another table that has it |
| `people` | Whether its rows are what people did. Those stay out of a copy and go away when the activity starts again |
| `columns` | What each column holds. One you do not name goes nowhere, neither to a copy nor to an export |
| `instance` | The table with one row for each course module, if you have one, and what in it follows the title and the settings |

| A column | Holds |
| --- | --- |
| `KeptColumn::value("text")` | Something that is the same anywhere |
| `Holds::Decimal` | A number that has to stay exact |
| `Holds::Row("card")` | A row of another of your tables, which has another identifier in the new place |
| `Holds::Known(Identities::ACCOUNT)` | A person, a group or a course module |
| `Holds::File(AREA)` | A file of one of your areas. A copy has a file of its own |
| `Holds::Content("question")` | The text of a teacher, with the files inside it. Its place is `question:<id of the row>`, the one you give to `Activities::keep_content_in` |
| `Holds::Author` | Whoever wrote it. Where they are not, it is whoever brings it in |
| `Holds::Course`, `Holds::Campus` | The course; something that only this campus has, such as a role |

Each table needs a primary key `id` with an identifier. A row that needs something that did not come is left out, with those that need it. With `.optional()` the row stays and forgets it.

Write a hook yourself only for what this does not cover, such as a limit that an export could pass, and call these from it.

## The page of an activity

Every activity is at `/courses/{course}/activities/{module}`. The content of the course links there. The page shows, from top to bottom:

1. The head and the tabs of the course, with its index at the side.
2. The title, with the icon and the name of the type, and the tabs of the activity: itself, [your pages](#pages-of-its-own), its settings and, under **More**, its permissions, its exceptions and the grades given. Whoever only has the first sees no tabs.
3. The state of the person, and the dates and limits **as they apply to them**, with their exceptions.
4. Your view.
5. The previous and the next activity, among those the person may open.

You get the rest without writing it:

- Whoever may not see the activity finds no page.
- Whoever sees it and may not enter yet reads what is missing, condition by condition. **Your view is not rendered**, and the API keeps the settings from them.
- Opening the page counts as a view, and completes the activity when the teacher asked for that.
- If your view fails, the page says so in its place and the rest stays.

## The view

The package of the client half exports `activity`:

```ts
import type { ActivityPlugin } from "@kampus/web/host";

import { PollView } from "./PollView";

export const activity: ActivityPlugin = { code: "activity_poll", render: PollView };
```

The build of the client finds the folder and writes the registry; there is no list to edit. `render` is a server component and receives:

| Prop | What it is |
| --- | --- |
| `course` | The course |
| `module` | The course module: its `id`, title, dates and the rest |
| `settings` | What it keeps, by key |
| `state` | How far the person is, or `null` when nothing is known |
| `language` | The language of the reader |

What answers a click is a client component inside it, which asks the routes of your plugin. Bring it with `next/dynamic` from a small client file, `lazy.ts`: the page of an activity knows every type of the campus, and this way the code of yours comes only where it is shown. The check of the repository asks for it. Draw no title: the page has it.

## Pages of its own

What is not for everybody, such as what people handed in or the questions of a quiz, goes in a page of its own beside the view:

```ts
export const activity: ActivityPlugin = {
  code: "activity_poll",
  render: PollView,
  pages: [{ code: "votes", label: "activity_poll.page.votes", icon: "list", offered: mayReview, render: VotesPage }],
};
```

| Field | What it is |
| --- | --- |
| `code` | Its part of the address, `/courses/{course}/activities/{module}/votes`: lower case, with dashes. `settings`, `permissions`, `exceptions` and `history` are of Kampus |
| `label` | The key of its name in your texts, a word or two: the text of the tab and the title of the page |
| `icon` | Its icon, by name |
| `offered` | Whether this person is offered it. Who is not finds no tab, and a page that does not exist |
| `render` | A server component. It receives the same as the view and `asked`, the parameters of the address |

The tabs follow the order you give. Write their links with `activityHref(course.id, module.id, "votes")`. `offered` only decides what is shown: the routes behind the page ask for the permission again.

## What people do

An activity tells the rest of Kampus what happens in it. Your service calls:

| When | It calls |
| --- | --- |
| Anybody reads or changes anything of a course module | `Activities::opened(actor, id, NAME, services)`. It answers `not_found` to whoever does not see it and to the identifier of another type, and `permission_denied` to whoever may not enter yet. What it gives has the dates and limits that apply to the person |
| A person submitted | `Progress::notify_submission_in(conn, module, account)`, in the transaction that keeps it; `withdraw_submission_in` when they take it back ([progress](/plugin-developers/apis/progress/)) |
| People have grades | `Records::submit_activity_grades_in(conn, …)`, many at once ([grades](/plugin-developers/apis/grades/)) |
| Somebody looks at the work of others | `Activities::reviewed(actor, permission, …)`, which says of whom: everybody, or those of their groups when groups are separate |
| It shows a list of its people | `Roster::page(…)` of `kampus_activity::people`, [below](#the-people-of-an-activity) |
| A teacher does it for many people at once | `Progress::set_submitted_in(conn, module, &accounts, true)` |
| It needs the dates of somebody else | `Activities::effective_values(module, account)` |

:::caution
Your routes are public like any other. The page hides your view from whoever may not enter, but nothing stops them from calling your API, so **every** route starts with `opened`. A test of the tutorial proves it: *nobody votes where they may not enter yet*.
:::

A table of yours that belongs to a course module points to `activities.course_module` with a foreign key and `Cascade`.

### The people of an activity

Who handed in, who is missing, what each one chose: every type ends up with that list, and a course may have twenty thousand people. A `Roster` gives it by name and in pages, once you say which permission lets somebody look at the work of others and which one is needed to take part:

```rust
const ROSTER: Roster = Roster { review: VIEW_ANSWERS, take_part: ANSWER };

let took: Vec<Uuid> = self.who_answered(id).await?;
let page = ROSTER.page(actor, (&opened, &took), &asked, &page, services).await?;
```

`Asked` holds what is searched: some words of the name, a group, and those who took part or those who did not. The page brings the people with the name they show, whether they are still in the course, how many are expected and how many took part. Whoever looks sees only the people whose work they may see, so there is nothing to filter afterwards. `ROSTER.missing(…)` gives everybody who has not taken part, and `Notify::notify_people(type_code, (campus, &people), &payload, cause)` tells them all the same in one statement, once for each cause. Do it from a job, not while somebody waits.

With `taking_part` your type also says who took part to the [reports of the course](/teachers/reports/). Without it the report can only say who *opened* the activity, and says it with that word. When what counts is a row of a table of yours, name it:

```rust
const ANSWERED: TookPart = TookPart { table: "answer", account: "account_id", at: "answered_at", only: None };

taking_part: Some(TakingPartDeclaration {
    review: VIEW_ANSWERS,
    take_part: ANSWER,
    read: |ask| Box::pin(KEPT.took_part(&ANSWERED, ask)),
}),
```

`review` and `take_part` are the same two permissions of the `Roster`, so the report says of each person what your page says. `only` keeps the rows with a value in a column, such as the work that was handed in and not the drafts.

In the client, `usePagedRead` shows it [a page at a time](/plugin-developers/client/data/#long-lists). To give the list as a file, write each line with `kampus_common::text::csv::line`, which quotes what a spreadsheet would misread.

## The list of the activities

The activities of a course are listed together, with what each person has to do. `summarise` tells it for your type:

```rust
summarise: Some(SummaryDeclaration { review: VIEW_ANSWERS, read: summary }),
```

`read` receives **all** the course modules of your type at once, so answer with one query, not one for each. For each it tells where the person stands (`Nothing`, `Started`, `HandedIn`, `Returned` or `Graded`) and, in those listed in `reviewed`, how many people handed something in and how many wait to be graded. `review` is the permission of your plugin to look at the work of others.

## Rules of progress

A teacher can always ask that a person opens an activity or marks it as done, and what your features allow: that they submit it, get a grade or pass. `progress_rules` adds what is particular to your type, such as using every attempt. Progress never calls you: when a person meets the rule, or stops meeting it, your service says so with `Progress::report_type_rule(module, account, code, met)`.

## Access conditions

A plugin can also add a **kind of condition** in `condition_kinds`, something a teacher requires before a person enters. Kampus keeps the tree of *all*, *any* and *not*; each leaf of your kind is a row of a table of yours, with a foreign key to `activities.condition`. You give four functions:

| Function | Does |
| --- | --- |
| `store` | Checks the parameters and keeps the leaf, with the connection it receives. A `validation` error refuses the whole tree |
| `params` | Gives the parameters back to the editor; `None` when what it depended on is gone |
| `met` | Says which of **several** leaves a person meets. A page asks for all its activities at once, so answer with one query. A leaf you leave out is broken, and never opens anything |
| `depending_on` | The leaves that depend on a course module, so that deleting it can warn. Use `nothing_depends` when that never happens |

The text `<kind>.condition` tells people what they need, filled in with the parameters of the leaf. The kinds of the core show the pattern: `crates/activities/src/settings/conditions.rs`, and the same file of `progress` and `records`.

:::note[Status]
The server accepts the kinds of any plugin, and the page of an activity explains them. The editor of conditions of the client only offers those of the core, so today a condition of yours is set through the API.
:::

## The rules of the type

`kampus_activity::conformance::problems` checks them in your tests, and the server again when it starts:

- the plugin declares one type, whose code is its name, with a summary and an icon;
- no two settings share a key;
- its rules of progress are of its own type, and its codes start with its name;
- its dates are instants, and its grades read settings that are numbers;
- its tables go with their course module, and what they keep is taken out and brought in;
- what people did in it starts again, and has a privacy handler;
- it declares no widget and no outline.

## The kit

`crates/activity/tests/support` runs, on a whole site, what every activity promises. Give it your type, what a teacher sets and what a person does:

```rust
keeps_the_contract(&Subject {
    code: "activity_poll",
    settings: || json!({ "question": "Where to?", "options": "The coast\nThe museum" }),
    prepare: None,
    read: Some("/activity_poll/polls/{module}"),
    take_part: Some(vote),
})
.await;
```

If the teacher does something beyond the settings, such as adding files, tell it in `prepare`. The kit uses `kampus-files`, `kampus-courses`, `kampus-events` and `kampus-server`, which go in the `[dev-dependencies]` of your crate.

It checks that only the course reads it, that hidden and restricted ones are closed in your routes too, that seeing it as a learner changes nothing, that a person receives their data and it is erased, and that it is copied, started again, deleted and taken to another course whole.

## Checklist

- [ ] Every route starts by asking for the course module as the caller sees it.
- [ ] [Seen as a learner](/plugin-developers/quality/seen-as-another-role/) it shows what a learner sees, and nobody's answers.
- [ ] The view reads well with nothing in it yet, for whoever teaches and for whoever learns.
- [ ] It works in light and in dark, on a narrow window and with the keyboard.
- [ ] What people do in it is exported and erased by a [privacy handler](/plugin-developers/apis/privacy/).
- [ ] Changing a setting after people took part breaks nothing. In the poll, the vote keeps the words of its option.
- [ ] The texts are in every language you support, with the name, the explanation and a label per setting.

## Next

[Build one](/plugin-developers/tutorials/activity/) · [Courses and groups](/plugin-developers/apis/courses/) · [Grades](/plugin-developers/apis/grades/) · [Progress](/plugin-developers/apis/progress/)
