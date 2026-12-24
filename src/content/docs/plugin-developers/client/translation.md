---
title: Texts and translation
description: Keeping every text out of the code, plurals, dates and numbers, and adding a language.
sidebar:
  order: 6
---

Every text that a person reads is in `web/strings/<language>.json`, one file for each language, and the code only knows keys. So anybody can translate a plugin without knowing how to program.

```json
{
  "widget_agenda.about": "The next dates of the user, from every calendar they follow",
  "widget_agenda.empty": "There are no dates to show.",
  "widget_agenda.name": "Agenda"
}
```

- A flat list, in alphabetical order. The values are text and nothing else.
- Each key starts with the name of the component and a dot. The build refuses any other.
- English is required, and is what is shown when another language lacks a text.
- The name of the file is the code of the language: `es.json`, `pt.json`, `pt-BR.json`.

## Using them

```tsx
const { t } = await requestI18n();   // on the server
const { t } = useI18n();             // in the browser

t("widget_agenda.empty")
t("widget_bookmarks.remove.of", { title: link.title })
```

`{title}` in the text is replaced by the value. Do not join pieces: `t("remove") + " " + title` assumes the order of the words of your language.

### Plurals

Give a number called `n`, and write a text for each form of the language:

```json
{
  "widget_agenda.count.one": "{n} date in the next {days} days",
  "widget_agenda.count.other": "{n} dates in the next {days} days"
}
```

```tsx
t("widget_agenda.count", { n: list.length, days })
```

The forms are those of `Intl.PluralRules`: English and Spanish use `one` and `other`; Polish also `few` and `many`; Arabic has six. `other` is always needed.

### Dates and numbers

| | |
| --- | --- |
| `date(iso)` | The day and the hour |
| `day(iso)` | The day |
| `relative(iso)` | "2 hours ago", and the date after a week |
| `number(value)` | With the separators of the language |

## The keys that Kampus looks for

| Key | For |
| --- | --- |
| `<component>.name`, `<component>.about` | The name and the description, where people choose a widget, an outline or an activity, and in the administration |
| `<permission>.permission` | The name of a permission |
| `<component>.setting.<key>`, `<component>.setting.<key>.hint` | A setting and its help, whether of a scope, of a widget or of an activity |
| `<component>.choice.<key>.<option>` | An option of a setting that is a choice |
| `<component>.group.<group>` | The title of a group of settings |

`<key>` is that of the declaration without the name of the component: `widget_bookmarks.limit` is told by `widget_bookmarks.setting.limit`. The repository check asks for the names, the descriptions and the settings.

If any other is missing, people see the `summary` of the declaration, in English, or the code.

## The words of the campus

A campus may call a course a *subject*, or a section a *week* ([terms](/reference/features-and-terms/)). So a text never writes one of those nouns: it names the term, and people read the word of their campus, or of the course in its pages.

| In the text | English | Spanish | With *asignatura* |
| --- | --- | --- | --- |
| `{courses.course}` | course | curso | asignatura |
| `{Courses.course:many}` | Courses | Cursos | Asignaturas |
| `Create {courses.course:a}` | Create a course | | |
| `Volver {courses.course:al}` | | Volver al curso | Volver a la asignatura |
| `{Courses.course} cread{courses.course:o}.` | | Curso creado. | Asignatura creada. |

- A capital at the start of the name gives a capital at the start of the word, and `:many` gives the word for several.
- What goes with the word agrees with it: `:a` is "a" or "an"; `:al` is "al" or "a la". Each language has the forms its sentences need, in its own texts, as `grammar.<form>`. Use those there are before adding one.
- The terms are those that Kampus and its plugins declare. For a noun of your plugin, [declare yours](/plugin-developers/apis/customisation/#words) and write its usual word in your texts, as `<code>.term.one`, `<code>.term.many` and, where words have a gender, `<code>.term.gender`.
- The emails and the notifications that the server writes name no term: write the plain word there.

When a component needs the word on its own, it asks for it:

```tsx
const term = await requestTerms(course.scope);   // on the server
const term = useTerms(course.scope);             // in the browser

term("courses.section").singular
```

## How to write

- Short, and with the words of whoever uses it: "Remove", not "Execute the deletion".
- A formal and neutral tone, without jokes or exclamations. Institutions of many kinds will read it. In Spanish, *usted*.
- An error says what happened and what to do: "Write an address that starts with https:// or http://."
- Without internal names: no *widget*, *scope* or *slug* where a person will read them.
- With the final full stop if it is a sentence, and without it if it is a label.

A text may take a third more room in another language. Look at your component in German or Spanish before deciding a width.

## Adding a language

Copy `en.json`, translate the values, and check that the `{names}` stay the same. Then build the client again: there is no list of languages to edit.

The administration chooses which languages the site offers, in **Appearance › Languages**, where it also says how much of each is translated.

## Common mistakes

| Mistake | |
| --- | --- |
| A text in the code "for now" | It is the one that is never translated |
| Reusing a key of the client (`t("course.grades")`) | It is not part of the host, and may change. Write your own |
| A text inside a picture | Nobody can translate or read it aloud |

## See also

[Texts on the server](/plugin-developers/apis/texts/) · [The words of a campus](/plugin-developers/apis/customisation/#words)
