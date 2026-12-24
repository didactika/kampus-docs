---
title: Views
description: What a plugin can show, how a person acts on it, and how it says that something is wrong.
sidebar:
  order: 6
---

A plugin sends no HTML, no styles and no scripts. It answers a **view**, which says *what* to show, and the campus draws it. So it looks like the rest of the campus, follows its theme, works with a keyboard and a screen reader, and fits a phone, with nothing for you to do.

```rust
View::new()
    .title(text("name"))
    .with(Text::new(text("welcome")))
    .with(List::new(items).empty(text("none")))
```

The title is that of the page or, in a widget, the heading over its content. A view with nothing in it shows nothing, and a widget then leaves no room behind.

## Elements

| Element | In Rust | What it is |
| --- | --- | --- |
| Heading | `Heading::new("…")`, `Heading::detail("…")` | A title inside the view |
| Text | `Text::new("…")` | A paragraph, with its line breaks. No format is read in it |
| Number, day, moment | `Number`, `Day::new("2027-01-31")`, `Moment::new(at)`, `Moment::ago(at)` | Written as the person writes them, in their time zone. Never write a date as a text |
| Badge | `Badge::new("Late", Tone::Warning)` | A state |
| Progress | `Progress::new("Read", 3.0, 10.0)` | How much is done of what there is |
| Link | `Link::new("See all", "/local/suggestions/all")` | To a page of the campus or, by `https`, to another site |
| Button | `Button::new("Done", "done")` | An action of yours |
| Row | `Row::new().with(…)` | Several of the ones above on a line |
| Image | `Image::new(file, "What it shows")` | A file of your plugin |
| Notice | `Notice::new("…", Tone::Info)` | Something to notice |
| List | `List::new(items)` | Things, each with what goes under it, where it leads and what goes at its end |
| Facts | `Facts::new().with("Group", Text::new("A"))` | Names with their values |
| Table | `Table::new("Marks").column("Name").figures("Mark").row([…])` | Rows and columns; `figures` is a column of numbers |
| Form | `Form::new("Send", Press::new("leave"))` | What the person fills in |
| Section | `Section::new("Today").with(…)` | Elements that belong together, with a title |
| Columns | `Columns::new().with([…])` | Elements side by side, one under another when there is no room |

Tones are `Neutral`, `Info`, `Success`, `Warning` and `Danger`. You say what something means, and the theme says its colour.

## Actions

A button says the name of an action and what it receives:

```rust
Button::new(text("remove"), "remove")
    .input(json!({ "id": reminder.id }))
    .weight(Weight::Danger)
    .confirm(text("remove.title"), text("remove.text"))
```

- `weight` is how much it matters: `Main` for one in each view, `Normal`, `Quiet`, and `Danger` for what cannot be undone.
- `confirm` asks before. Use it for what loses something.

In `act`, your plugin does it and answers one or more of these:

| Answer | What happens |
| --- | --- |
| `Answer::view(view)` | Another view takes the place of the one shown |
| `.toast(Tone::Success, "…")` | A short message over the page |
| `Answer::go_to("/local/suggestions")` | The person goes to a page of the campus |
| `Answer::new()` | Nothing changes |

:::caution
What an action receives comes from a browser, and whoever sends it can change it. Look again whether that person may do that to that thing, also if you only showed the button to who may.
:::

## Forms

```rust
Form::new(text("leave"), Press::new("leave"))
    .field(Field::line("title", text("title"), "", 100).required())
    .field(Field::new("day", text("day"), Input::Day { value: None }).hint(text("day.hint")))
```

| Field | Your action receives |
| --- | --- |
| `Line`, `Lines` | A text, empty when nothing was written |
| `Number` | A number, or nothing |
| `Day` | `"2027-01-31"`, or nothing |
| `Moment` | An instant, or nothing. The person chooses it in their time zone |
| `Switch` | `true` or `false` |
| `One` | The value of the option, empty when none was chosen |
| `Several` | A list of values |

Read them into a structure with `action.filled()`. What may be empty is an `Option`. To know which thing the form is about, give an `input` to its `Press`, and read it with `action.form_input()`.

### What is wrong with a field

```rust
return Err(Problem::invalid("suggestions.empty").field("text", "required"));
```

The person keeps what they wrote, and reads the reason under the field. These rules have a text in every language of the campus: `required`, `length`, `min_length`, `max_length`, `max`, `range`, `positive`, `one_of`, `format`, `email`, `url`, `exists`, `repeated` and `time_zone`. Any other one reads "This value is not accepted".

## Lists by pages

A list and a table say how to reach their other pages. The campus draws the arrows, and calls your action:

```rust
let turn = |to: u32| Press::new("turn").input(to);
let pages = view::Pages {
    text: None,
    previous: (number > 1).then(|| turn(number - 1)),
    next: more.then(|| turn(number + 1)),
};
```

## Limits

| | |
| --- | --- |
| Elements in a view, and levels of one inside another | 5 000, and 6 |
| A text; a name, such as a label or a title | 10 000 characters; 300 |
| Columns of a table; options of a field | 20; 500 |
| What a button says its action receives | 4 KiB |
| What a person sends with an action | 256 KiB |

A view that goes over them is not shown, and counts as a failure of the plugin.

## Next

- [What a plugin may ask of the campus](/plugin-developers/installable/campus/)
- [Tests](/plugin-developers/installable/testing/)
