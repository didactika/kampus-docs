---
title: Customisation
description: The words your campus uses, features you turn off, custom fields on courses, page layouts, menus, the theme and rules, set per scope and copied with packages.
sidebar:
  order: 4
---

<!-- covers: manageLanguagePacks, renameTerms, defineCustomField, arrangeLayout, editTheme, createRule, switchFeature, shareCustomisation -->

Available since 0.1.0.

Customisation changes Kampus without code. Everything here is set in a scope (the platform, a campus, a category, a course or a section) and applies there and below: the nearest scope that sets something wins, unless a scope above **locks** it. Every answer says where its value came from, and every change is recorded with who made it, before and after.

## The languages of your campus

**Administration › General › Languages and time zone** lists every language Kampus has texts for, with how much of each one is translated. Turn on the ones your campus offers: people choose among them, at the foot of every page and in their account, and texts such as notifications are written in them. A text a language still lacks reads in English, which is the base and always stays installed.

**Default language** is the one for whoever has not chosen any and whose browser asks for none of those installed. To uninstall it, choose another one first. Uninstalling a language deletes nothing: install it again and everything written in it is back.

Whoever runs the platform sets the languages of every campus in the same page, and may lock them; a campus then sees them without being able to change them. New languages arrive with a new version of Kampus.

## The time zone of your campus

In the same page you choose the **Time zone of the campus**. Whoever has not chosen one in their profile reads dates and times in it, and what is counted by days, such as visits to a course, uses its days. While you have not chosen one, the page says so: each person sees the time of their device, and days are counted in UTC. Choose it before your courses start, because the visits already counted keep the day they had. Whoever runs the platform may set it for every campus.

## The words of your campus

Kampus calls things by their usual names: course, category, section. With `customise.term.manage` you rename them, per language, with a singular and a plural: a faculty can call its courses "subjects" while another keeps "courses". Every page then says your word: its titles, its buttons and its messages. A language you do not rename keeps the declared word, and removing your word brings back the one from above.

| Term | English | Spanish |
| --- | --- | --- |
| `courses.category` | category / categories | categoría / categorías |
| `courses.course` | course / courses | curso / cursos |
| `courses.section` | section / sections | sección / secciones |

In the languages whose words have a gender, such as Spanish, choose the one of yours, so that what goes with it agrees: *Asignatura creada*, and not *Asignatura creado*. If you leave it empty, your word takes the gender of the one it replaces.

The emails and the notifications keep the usual name for now.

Lock a word to keep it in every scope below: renaming it there is refused until you unlock it.

## Turning features off

With `customise.flag.manage` you turn features on or off in a scope. Turning one off hides what it offers there, and keeps its data: turning it back on brings everything back.

| Feature | On by default | When it is off |
| --- | --- | --- |
| `courses.groups` | Yes | Nobody can create groups in the courses below; existing groups stay |

A course or a section can turn a feature back on, unless a scope above locks it off. **Use the default**, beside a feature you have set, removes your choice, and the feature is again as it comes by default.

## Custom fields on courses

With `customise.field.manage` in a campus or a category you add fields that every course below it has, for example credits, a level or a tutor. Each field has a code unique in its scope, a name, and a type:

| Type | Holds |
| --- | --- |
| Text | Text up to its length (1000 characters unless you set one) |
| Integer | A whole number |
| Date | A day |
| Boolean | Yes or no |
| Choice | One of its choices |
| Choices | Any of its choices |
| Account | A person of the campus |

A field is **public**, seen by whoever sees the course, or **private**, seen only with `customise.field.view`. Teachers fill the fields of their courses with `customise.field.edit`. When a category defines a field with the same code as one of the campus, its own applies to its courses. Deleting a field deletes its values.

## Page layouts

The home and the page of a course are made of **widgets** on a grid of twelve columns. With `customise.layout.manage` you arrange them, with **Edit mode** in the bar of the page itself: add, drag, resize, write the texts, and open the configuration of each one. What people see is saved as you do it.

| Widget | Shows | Where |
| --- | --- | --- |
| Welcome | A greeting with the look of the campus and, when it is tall enough, the figures of the reader: their courses in progress, the dates ahead and what is unread | Home |
| My courses | The courses the reader takes part in, with how far they have gone in each | Home |
| Course catalogue | The courses, with search and filters | Home |
| Recent notifications | The latest of the reader | Home |
| Text | A heading and a text of yours, in each language | Both |
| Course content | The sections and activities. Always there | Course |
| Course summary | The summary, dates and owners. Always there | Course |
| Progress, Grades | Those of the reader in the course | Course |
| Upcoming dates | On the home, those of everything the reader follows; in a course, its own | Both |

The plugins that are installed add more. A campus that has not arranged its home has the welcome, the dates ahead, the courses of the reader and their latest notifications.

A page follows the nearest arrangement: the one of the course, that of its category, that of the campus. **Lock for the levels below**, in the bar of a widget, places it for every page below, where it can be neither moved nor removed. Each person arranges **their own home**, starting from the one they are given.

A widget can also be shown only to people with a given permission. If a widget is no longer installed, the page is shown without it.

## Page templates

In **Administration › Appearance › Page templates** you prepare different pages for different people or courses: a home for teachers and another for new learners, or a page for every course of a faculty.

1. **Add a template** for the home or for the page of a course. It starts from an empty page or from the one of the campus.
2. In **Arrangement**, turn on Edit mode and place its widgets. They show their names, since the content depends on who looks.
3. In **Audience**, say whom it is for. A home: people by their role, by the category or course they are in, by their groups, or one by one. A course: those of some categories, or chosen one by one.
4. In **Application**, look at how many it reaches, and use **Preview as a person** to see the home of someone.

The templates are **tried in order**, and the first one that reaches a person or a course gives them the page. Change the order with **Move up** and **Move down**: put the most particular first.

Whoever has arranged their page keeps it. To change that:

| | |
| --- | --- |
| **Impose the template over the arrangements of each one** | It is shown to everybody it reaches, whatever they had. If you stop imposing it, each one gets theirs back |
| **Apply over the arrangements of each one** | Discards the arrangements each one made, once. It cannot be undone, but they can arrange their page again |

## The catalogue of courses

In **Administration › Courses › Catalogue** you decide, in order:

| | |
| --- | --- |
| **Filters** | By what people narrow it down: category, language, state, or a custom field |
| **Fields of a card** | What a course shows besides its name, category and summary |
| **Orders** | Those that can be chosen. The first is the one it opens with |
| **Saved searches** | Searches with a name, to start from, such as "Courses in English" |

A list left empty takes what applies above the campus, and **Use the configuration of the level above** goes back to it in all of them. A category can have its own.

## Menus

You set them in **Administration › Appearance › Menus**. The main navigation (`customise.main`) and the links at the foot of every page (`customise.footer`) are menus you set with `customise.menu.manage`. Each item has a label, a path of the site (such as `/my-courses`) or a web address, and optionally the permission that shows it; items can hold items, three levels deep, up to 100 in all. People see only the items they may see, and a hidden item hides the ones under it.

## Theme

The theme sets the look of the site, with `customise.theme.manage`, in **Administration › Appearance › Theme**, where you see a preview before saving. There too, in **Name, logo and mark**, are the name of the campus, its **Logo**, wide, for the head of every page and the mail, and its **Mark**, square, for beside the name. Both are PNG, JPEG or WebP images of up to 1 MB. The theme covers the colours, the fonts, the size of text, the corners, the density, the motion and whether the site is light or dark. It follows Material Design, and its defaults are Didactika's colours. A scope sets only the tokens it wants to change; the others come from above. A locked theme keeps the scopes below from changing anything.

| Tokens | What they are |
| --- | --- |
| `brand` | The colour of your logo, used in the header and the gradient of the brand |
| `primary`, `secondary`, `accent` | The colour of what is chosen, active or the main action; a quieter colour; a colour to highlight |
| `neutral` | The colour the backgrounds, surfaces and text are made from |
| `danger`, `success`, `warning`, `info` | What removes or fails, what is done, what needs attention, what informs |
| `font_family`, `font_family_brand` | The fonts of the text and of the headings, such as `"IBM Plex Sans", sans-serif` |
| `font_size` | The size of normal text, in pixels (12 to 24); every other size follows it |
| `radius` | How round the corners are, in pixels (0 to 28); 0 makes every shape square |
| `density` | `comfortable`, or `compact` for smaller controls that fit more on a screen |
| `motion` | `full`, or `reduced` for no animation |
| `scheme` | `system` to follow each device, or `light` or `dark` |

Colours are written as `#rrggbb`. From each one Kampus makes a whole range of tones and picks, for the light and the dark scheme, the tone of each use: buttons, the text on them, softer backgrounds, borders and surfaces. If the colour you give is too light or too dark to read, Kampus uses the nearest tone of the same colour that is readable. So every text keeps a contrast of at least 4.5 to 1 on its background, as WCAG 2.2 AA asks, whatever colours you choose.

## Rules

A rule does something on its own when something happens: "when someone enrols in a course of this category, add them to the Newcomers group". With `customise.rule.manage` you write rules in a scope, and they react to what happens there and below. Each rule has:

| Part | What it is |
| --- | --- |
| Trigger | What happens, such as `enrol.enrolment_created` |
| Conditions | Optional: comparisons on what the event says (equal, not equal, one of, present), combined with all, any and not |
| Actions | What it does, in order, with their parameters, such as `courses.add_to_group` with the group |

Rules never run code of their own: only the actions the parts of Kampus offer. You can only write a rule whose actions you could do yourself, and it keeps acting as you: if you lose a permission an action needs, that action fails. Changing a rule makes you its owner.

Each time a rule reacts, Kampus records it: succeeded, failed with the reason, or skipped when its conditions did not hold. A failed action is not tried again, and the actions before it stay done. A rule cannot react to what its own actions do, and chains of rules stop after five steps. Turn a rule off to keep it without it running.

## Packages

A package copies customisation from one scope to another, or to another campus. With `customise.package.manage` you export what a scope sets itself, of the kinds you choose: terms, flags, fields (without their values), layouts, menus, the theme and rules. What the scope takes from above is not exported.

Importing goes in two steps. First Kampus reads the package and checks every item against the scope it goes into: that the parts of Kampus there declare it, that nothing above locks it, and that you hold the permission of each kind. What needs something this campus does not have, such as a part of Kampus or a menu, is listed with what it is missing, and the rest can be applied without it. It shows the differences, what it adds and what it changes, with the value before. Nothing changes until you apply it; then everything is written at once, or nothing is, and the history shows it as one change. A package is applied once.

An import adds and changes, it never removes. A field keeps its type: a field of the same code with another type is refused. Rules are matched by name, and you become their owner. A rule parameter that names a record, such as a group, keeps naming that record: check rules after importing them into another course.

## Customisation permissions

| Permission | What it allows | Default roles |
| --- | --- | --- |
| `customise.term.manage` | Rename the words of a scope | Administrators, Manager, Teacher |
| `customise.flag.manage` | Turn features on or off | Administrators, Manager |
| `customise.field.manage` | Add and delete custom fields | Administrators, Manager |
| `customise.field.view` | See private custom fields | Administrators, Manager, Teacher, Non-editing teacher |
| `customise.field.edit` | Fill the custom fields of a course | Administrators, Manager, Teacher |
| `customise.layout.manage` | Arrange the widgets of pages | Administrators, Manager, Teacher |
| `customise.menu.manage` | Set the menus | Administrators, Manager |
| `customise.theme.manage` | Set the theme | Administrators, Manager |
| `customise.rule.manage` | Write, change and remove rules | Administrators, Manager |
| `customise.package.manage` | Export the customisation of a scope and import packages | Administrators, Manager |
