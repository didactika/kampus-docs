---
title: Design system
description: Which component to use for what, so that a plugin looks and behaves like the rest of Kampus.
sidebar:
  order: 2
---

`@kampus/ui` is the design system of Kampus: components with a fixed meaning, patterns for what repeats, icons and the theme. Under it is [MUI](https://mui.com/material-ui/), whose components you can use directly: the theme already gives them the look of the campus.

The rule for choosing: **a component of `@kampus/ui` if there is one; otherwise, one of MUI; your own only if there is neither**. The props of each are in the [reference](/reference/components/).

## Actions

| You need | Use |
| --- | --- |
| The main action of a place | `<Button variant="filled">`. One in each area |
| An important action beside it | `variant="tonal"` |
| An ordinary action | `<Button>`, outlined |
| The least important, or a link to a page | `variant="text"`, with `href` |
| To remove or stop something | `tone="danger"`, and `ConfirmDialog` before doing it |
| An icon on its own | MUI's `IconButton` with `aria-label`, inside a `Tooltip` |

```tsx
<Button variant="filled" icon="add" busy={saving} onClick={save}>
  {t("widget_example.add")}
</Button>
```

The text says what will happen, with a verb: "Add link", never "OK".

## Showing

| You need | Use |
| --- | --- |
| A box with a title, inside a page | `SectionCard`, or MUI's `Card` in a widget |
| A state or a count | `StatusBadge` with its `tone` |
| Progress that can be measured | `ProgressRing`, or MUI's `LinearProgress` |
| How many people chose something | `Tally`, a bar with its number beside it; one under another they compare at a glance |
| A list with something to do in each row | `RowList` and its `Row` |
| Data in columns | MUI's `Table`, with `size="small"` |
| An icon that stands for something | `IconTile` |
| A picture for something that has none | `CoverArt` with a `seed`, always the same for each thing |
| Nothing to show | `EmptyState`, from the host |

## Choosing and searching

| You need | Use |
| --- | --- |
| One of a few ways of seeing the same | `ViewToggle` |
| One of a list, in a bar | `PillSelect` |
| One of a list, in a form | `SelectField` |
| Several | `MultiSelectField` |
| To search and filter | `ListToolbar`, with a `FilterGroup` for each filter |
| Pages of a list | `Pager`, with the sizes of `listSizes()` |

The components of `@kampus/ui` contain no texts: you give them all, so that they speak the language of the reader.

## Telling

| You need | Use |
| --- | --- |
| The result of an action | `useToast()`: `toast(t("…"), "success")` |
| An error in a field | The `error` of the field |
| That there are changes to save | `ChangesBar` |
| A short wait | `<Loading label={t("…")} />` |
| Something that must be read before going on | MUI's `Alert`, in its place in the page |

Use a dialog only when the person has to decide something now.

## Measures

Give spaces in units of the theme (`p: 2.5`, `spacing={1.5}`), never in pixels. A card of a widget has 2.5 of padding at the sides. For room that changes with the screen: `{ xs: 1, md: 2 }`.

Write directions as `insetInlineStart`, `marginInline`, `textAlign: "start"`, instead of left and right. In a language that is written from right to left, everything turns by itself.

## What never to do

- A colour, a font, a radius or a shadow of your own. A campus changes its theme and yours would stay behind: see [themes](/plugin-developers/client/theming/).
- A page title (`h1`). The page already has one. The heading of a widget is an `h2` with the look of an `h4`.
- `gradient-soft` by hand: it is the `IconTile`. The repository check refuses it.
- Styles for what is outside your component.
