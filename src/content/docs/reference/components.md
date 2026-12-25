---
title: Design system components
description: Every component and pattern of @kampus/ui with its props, from their types.
sidebar:
  order: 12
---

<!-- Generated from the types of Kampus 0.1.0; do not edit. -->

What `@kampus/ui` exports, for the pages of the client and of plugins. When to use each one is in [the design system](/plugin-developers/client/design-system/). A component that builds on one of MUI also takes the props of that one.

## Components

### Button

A button with the meaning Didactika gives it: `filled` is the main action of an area (one per area), `tonal` and `elevated` important ones beside it, `outlined` an ordinary action and `text` the least. Its tone says what it does: `danger` removes or stops and always asks first, `success` starts a process. While `busy` it cannot be pressed again.

```tsx
<Button variant="filled">Save</Button>
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `variant` | `"filled" \| "tonal" \| "elevated" \| "outlined" \| "text"` | no | How much it stands out. |
| `tone` | `"primary" \| "danger" \| "success"` | no | What it does. |
| `icon` | `string` | no | The name of an icon before its text. |
| `busy` | `boolean` | no | Whether the action it started is still running. |

### ButtonGroup

Buttons that belong together. Connected, they touch as one control, with full corners at the ends; standard, they sit apart with a gap.

```tsx
<ButtonGroup label="View" connected>…</ButtonGroup>
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `label` | `string` | yes | What the buttons are about, for assistive technology. |
| `connected` | `boolean` | no | Whether the buttons touch as one control. |
| `children` | `ReactNode` | yes | The buttons. |

### ConfirmDialog

The question asked before an action that removes or stops something. Its title asks, its body says what stays and what is lost, and its confirm button takes the tone of the action. Escape and the cancel button close it without acting.

```tsx
<ConfirmDialog open title="Delete the course?" …>Its activities and grades are deleted too.</ConfirmDialog>
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `open` | `boolean` | yes | Whether it is open. |
| `title` | `string` | yes | The question, such as "Delete the course?". |
| `children` | `ReactNode` | yes | What stays and what is lost. |
| `confirmLabel` | `string` | yes | The text of the button that acts, such as "Delete". |
| `cancelLabel` | `string` | yes | The text of the button that does not. |
| `tone` | `ButtonTone` | no | What the action does; `danger` unless said otherwise. |
| `busy` | `boolean` | no | Whether the action is running. |
| `ready` | `boolean` | no | Whether the action can be done now; when not, the body says why. |
| `onConfirm` | `() => void` | yes | Acts. |
| `onClose` | `() => void` | yes | Closes it without acting. |

### Icon

An icon by name, in the colour of the text around it. It is decorative unless it has a label, which names it for assistive technology. A theme that overrides the name changes it everywhere at once.

```tsx
<Icon name="delete" />
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `name` | `string` | yes | The name of the icon, as Material Symbols names it (`delete`, `edit`, `visibility`…). |
| `label` | `string` | no | What the icon means, when nothing beside it says so. |
| `size` | `keyof typeof SIZES` | no | How large it is. |

### IconTile

An icon on a soft tile of the brand: the mark of a section, a widget, a row of a list or a dialog. One size for a heading or a row, a smaller one for dense rows, a larger one for the head of a page.

```tsx
<IconTile name="devices" />
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `name` | `string` | no | The icon, by name; or `text` instead, such as the number of a section. |
| `text` | `string` | no | A short text instead of an icon. |
| `size` | `keyof typeof SIZES` | no |  |
| `tone` | `"primary" \| "success" \| "warning" \| "error" \| "info"` | no | The colour of the icon and its tile: the brand by default, or the tone of what it says. |

### Loading

The expressive loading indicator, for waits too short to measure: a shape in the primary colour that turns and changes form. `contained` puts it on a circle of the primary container, for use over content. For a long wait, or one whose progress is known, use MUI's `CircularProgress` or `LinearProgress`.

```tsx
<Loading label="Loading courses" />
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `label` | `string` | yes | What is being done, for assistive technology. |
| `contained` | `boolean` | no | Whether it sits on a circle of its own. |
| `size` | `number` | no | Its size in rem. |

### MultiSelectField

A list to choose several from, with its label above it like a text field. The options chosen show in the field as chips, each taken away with its cross or with Backspace; the list opens under it with a search, stays open while options are chosen, marks those chosen and lists the options of a group together under its name. A value with no option is never dropped by choosing others. A hidden input per value carries them in the form around it.

```tsx
<MultiSelectField label="Groups" name="groups" options={[…]} placeholder="Search" />
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `label` | `string` | yes | The visible label. |
| `options` | `SelectOption[]` | yes | The options. |
| `value` | `string[]` | no | The values chosen, when the field is controlled. |
| `defaultValue` | `string[]` | no | The values it starts with, when it is not; none otherwise. |
| `onChange` | `(value: string[]) => void` | no | Chooses the values. |
| `name` | `string` | no | The name it submits each value with, in a form. |
| `width` | `FieldWidth` | no | How wide it is, from what its options hold; the whole width when not given. |
| `hint` | `string` | no | Help under the list. |
| `error` | `string` | no | An error to show. |
| `onSearch` | `(words: string) => void` | no |  |
| `placeholder` | `string` | no | What the search says while nothing is chosen. |
| `noMatch` | `string` | no | What a search that finds nothing says. |
| `id` | `string` | no |  |
| `required` | `boolean` | no |  |
| `disabled` | `boolean` | no |  |

### SelectField

A list to choose one from, with its label above it like a text field. It opens a list of the design system, never the one of the browser: the option chosen carries a mark, the keyboard moves through it and types ahead, and a long list gets a search at its top. Options of a group are listed together under its name. A hidden input carries the value, so it takes part in the form around it.

```tsx
<SelectField label="Language" name="language" options={[…]} />
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `width` | `FieldWidth` | no | How wide it is, from what its options hold; the whole width when not given. |
| `labelHidden` | `boolean` | no | Whether its name is already written beside it, so its label is only read, not shown. |
| `label` | `string` | yes | The visible label. |
| `options` | `SelectOption[]` | yes | The options. |
| `name` | `string` | no | The name it submits with, in a form. |
| `value` | `string` | no | The value chosen, when the field is controlled. |
| `defaultValue` | `string` | no | The value it starts with, when it is not; the first option otherwise. |
| `onChange` | `(value: string) => void` | no | Chooses a value. |
| `hint` | `string` | no | Help under the list. |
| `error` | `string` | no | An error to show. |
| `onSearch` | `(words: string) => void` | no |  |
| `searchPlaceholder` | `string` | no | What the search says while empty, in a long list. |
| `noMatch` | `string` | no | What a search that finds nothing says. |
| `id` | `string` | no |  |
| `required` | `boolean` | no |  |
| `disabled` | `boolean` | no |  |

### StatusBadge

A state or a count, as a small pill tinted with the colour of its state, never white on white.

```tsx
<StatusBadge tone="success" label="Done" />
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `label` | `string` | yes | What it says. |
| `tone` | `"neutral" \| "primary" \| "accent" \| "info" \| "success" \| "warning" \| "danger"` | no | What it tells. |

### TextField

A text field with its label above it, as Didactika's forms have it, so the label is always read and never covers the value. Its hint and its error sit under it and are tied to the field; an error from the server is shown until the person types. It is a real input, so it takes part in the form around it, and what is written in it before the page is alive is not lost.

```tsx
<TextField label="Email" name="email" type="email" required />
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `label` | `string` | yes | The visible label; every field has one. |
| `hint` | `string` | no | Help under the field. |
| `error` | `string` | no | An error to show, such as one the server returned. |
| `width` | `"number" \| "short" \| "medium" \| "long" \| "full"` | no | How wide it is, from what it holds; the whole width when not given. |

### Toasts

The results of actions, as short messages stacked at the bottom right of the page: each in the tonal colour of what it tells, with its icon, a close button before it, and a line that shows the time it has left. A message leaves by itself (an error later than the rest), and waits while the pointer or the focus is on it. Messages are read out without moving focus: an error at once, the rest politely. At most three show at a time; the next wait.

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `closeLabel` | `string` | yes | The name of the close button, in the language of the page. |
| `lifetime` | `number` | no | How long a message stays, in milliseconds; an error stays half as long again. |
| `children` | `ReactNode` | yes | The page. |

### VisuallyHidden

Text that is read out and not shown, for what the page tells by its place or its colour alone.

```tsx
<VisuallyHidden>3 not read</VisuallyHidden>
```

## Patterns

### ChangesBar

The bar of a page being changed: it floats at the foot of the page, over the content, while there is something to keep or to give up, so the page itself keeps its layout. It says what is pending and offers to discard it or save it; other actions, such as going back to the default, sit before them. Its message is read out when it changes, and room is kept under the content so the bar never covers its end.

```tsx
<ChangesBar open message="3 unsaved changes" … />
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `open` | `boolean` | yes | Whether it shows. |
| `message` | `string` | yes | What is pending, such as "3 unsaved changes". |
| `label` | `string` | yes | The name of the bar, for assistive technology. |
| `saveLabel` | `string` | yes | The text of the button that saves. |
| `discardLabel` | `string` | yes | The text of the button that gives the changes up. |
| `onSave` | `() => void` | yes | Saves. |
| `onDiscard` | `() => void` | yes | Gives the changes up. |
| `busy` | `boolean` | no | Whether saving is running. |
| `dirty` | `boolean` | no | Whether there is anything to save; without changes only the discard button, as "Done", is offered. |
| `actions` | `ReactNode` | no | Other actions, before discard and save. |

### CoverArt

The cover of an item without an image of its own: a composition of the colour roles of the theme, chosen from the item's id so the same item always looks the same and items next to each other differ, with an icon of what it is. It follows the theme of the scope and both schemes, and draws nothing but CSS.

```tsx
<CoverArt seed={course.id} icon="science" />
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `seed` | `string` | yes | What chooses the colours and composition, such as the id of the item. |
| `icon` | `string` | no | The icon of what the item is. |
| `height` | `number` | no | Its height in pixels. |
| `children` | `ReactNode` | no | What sits over it, such as badges. |

### FactList

What there is to know of something: the name of each fact beside it, or over it on a narrow screen.

```tsx
<FactList facts={[{ label: "Version", value: "1.2.0" }]} />
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `facts` | `(Fact \| false \| null \| undefined)[]` | yes | The facts; what is false is left out. |

### FilterGroup

One filter of a list: a small title and its values as chips with their counts, any number of them on.

```tsx
<FilterGroup title="Category" values={…} selected={…} onChange={…} />
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `title` | `string` | yes | The title of the filter. |
| `values` | `FilterValue[]` | yes | Its values. |
| `selected` | `string[]` | yes | The values on. |
| `onChange` | `(selected: string[]) => void` | yes | Turns the values on. |

### ListToolbar

The toolbar of a list, as Didactika's lists have it: a search that applies while the person types (after a short pause, or at once with Enter or on leaving the field) and keeps the cursor where it is; right after it, the Filters button with the number of filters on, which opens the filters with a title and a reset; then the controls of the view; and the actions of the page at the end.

```tsx
<ListToolbar search={q} onSearch={setQ} searchLabel="Search courses" filters={…} />
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `search` | `string` | yes | The text searched. |
| `onSearch` | `(text: string) => void` | yes | Applies a search, after the person stops typing. |
| `searchLabel` | `string` | yes | The name and hint of the search field. |
| `filters` | `ReactNode` | no | The filters, shown in the drop-down of the Filters button. |
| `activeFilters` | `number` | no | How many filters are on. |
| `filtersLabel` | `string` | yes | The words of the Filters button and the head of its drop-down, and of its reset; every text comes from the caller. |
| `resetLabel` | `string` | yes |  |
| `onReset` | `() => void` | no | Clears every filter. |
| `view` | `ReactNode` | no | Controls of the view, such as the order and the layout. |
| `actions` | `ReactNode` | no | The actions of the page. |

### NavTabs

The pages of one thing (a course, an activity, an area of the administration) as tabs that stay on every one of them. They are links, so each opens in a window of its own and the page open is told as such. The tabs that do not fit go, from the last one, into a menu at the end, after which come the pages always kept there because they are rarely used; the page open never hides: it takes the place of the last tab that fits.

```tsx
<NavTabs label="Physics" tabs={[{ id: "grades", label: "Grades", href: "…" }]} moreLabel="More" current="grades" />
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `label` | `string` | yes | What the pages are of, for assistive technology. |
| `tabs` | `NavTab[]` | yes | The pages, the most used first. |
| `more` | `NavTab[]` | no | The pages rarely used, always in the menu at the end. |
| `moreLabel` | `string` | yes | The name of that menu. |
| `current` | `string` | no | The page open, among the tabs or in the menu. |
| `dense` | `boolean` | no | Smaller, for the tabs of something inside something else that has its own. |

### OrderButtons

Moves something of a list one place up or down, beside dragging it, so the keyboard and a touch screen do it too. The arrow that leads nowhere is disabled, never hidden.

```tsx
<OrderButtons index={0} count={3} onMove={(by) => move(0, by)} labels={{ up: "Up", down: "Down" }} />
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `index` | `number` | yes | Its place in the list, from 0, and how many the list holds. |
| `count` | `number` | yes |  |
| `onMove` | `(by: -1 \| 1) => void` | yes | Moves it one place: -1 up, 1 down. |
| `disabled` | `boolean` | no | Whether a move is running. |
| `labels` | `{ up: string` | yes | What the arrows say. |
| `names` | `{ up: string` | no | What the arrows are called, naming what they move, such as "Move Physics up"; what they say when not given. |

### Pager

The pages of a list, under it, as Didactika's lists have them: how many items per page on one side, from the sizes the list offers (12, 24, 48 and 96 unless it says others), only those smaller than the list, and All when the list has at most 500 items, chosen only on purpose; and on the other the range shown and the previous and next arrows. With 5, 10 and 200 offered and 10 items, the choice is 5 or All; when only one choice is left, none is shown. Of a list read by a cursor, whose length nobody counts, it says how many are known and whether more follow.

```tsx
<Pager total={62} page={0} size={12} … />
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `total` | `number` | yes | How many items the list has, or is known to have when `more` follow. |
| `more` | `boolean` | no | Whether more items follow those known, how many nobody says: there is a next page, and no All. |
| `page` | `number` | yes | The page shown, from 0. |
| `size` | `number` | yes | The items per page; 0 is the whole list. |
| `onPage` | `(page: number) => void` | yes | Changes the page. |
| `onSize` | `(size: number) => void` | yes | Changes the size. |
| `preferred` | `number` | no | A size the list prefers, offered beside the usual ones. |
| `sizes` | `number[]` | no | The sizes the list offers; 12, 24, 48 and 96 unless it says others. |
| `allUpTo` | `number` | no | The largest list "All" is offered for: 500 unless it says another, such as what a server gives at once. |
| `labels` | `{ perPage: string; all: string; previous: string; next: string; /** The range, as "1–12 of 62", or "1–12 of more than 12" when more follow. */ range: (from: number, to: number, total: number, more: boolean) => string; }` | yes | The words of the pager. |

### PillSelect

A short list in the chrome of a list (its order, the size of its pages): a pill as tall as the other controls of the toolbar, with an optional icon before it and a name for assistive technology. It opens a list of the design system, never the one of the browser, with a mark on the option chosen; `compact` makes it smaller, for a pager.

```tsx
<PillSelect label="Order" icon="sort" options={…} value="name" onChange={…} />
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `label` | `string` | yes | What it chooses, for assistive technology and as the tooltip of its icon. |
| `options` | `{ value: string` | yes | The options: value and text. |
| `value` | `string` | yes | The value chosen. |
| `onChange` | `(value: string) => void` | yes | Chooses a value. |
| `icon` | `string` | no | An icon before the list. |
| `compact` | `boolean` | no | Smaller, for a pager. |
| `opens` | `"below" \| "above"` | no | Where its list opens: below it, or above it when it sits at the foot of a page, such as a pager. |

### ProgressRing

How far something has gone, as a ring with its percentage in the middle and a name for assistive technology.

```tsx
<ProgressRing value={40} label="Course progress" />
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `value` | `number` | yes | From 0 to 100. |
| `label` | `string` | yes | What it measures. |
| `size` | `number` | no | Its size in pixels. |

### RowList

A list of rows, the same everywhere: each row an icon, what it is, a line about it and its actions, rounded and lit under the pointer, inside the card of its section. A row may be marked, such as something not read yet.

```tsx
<RowList label="Sessions"><Row …/></RowList>
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `label` | `string` | no | What the list is, for assistive technology. |
| `children` | `ReactNode` | yes |  |
| `icon` | `string` | no | Its icon. |
| `tone` | `IconTileProps["tone"]` | no | RowProps |
| `title` | `ReactNode` | yes | What it is. |
| `status` | `ReactNode` | no | How it stands, at the end of the line of its title. |
| `meta` | `ReactNode` | no | A line about it. |
| `actions` | `ReactNode` | no | Its actions, at its end; assistive technology says what the row is with them, so each only needs its verb. |
| `marked` | `boolean` | no | Whether it is marked, such as something not read yet. |

### ScrollRegion

What holds something wider or taller than its place, such as a table: it scrolls on its own, and while there is more than what shows the keyboard can reach it and scroll it with the arrows.

```tsx
<ScrollRegion label="Participants" framed><Table>…</Table></ScrollRegion>
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `label` | `string` | yes | What it holds, for assistive technology. |
| `tall` | `boolean \| number` | no | Whether it also scrolls down, at the height of most of the screen or of some pixels, so a sticky head stays in sight. |
| `framed` | `boolean` | no | Whether it is drawn as a card; without it, it has no edge of its own. |
| `busy` | `boolean` | no | Whether what it holds is about to change, such as while another page of a list is read: it shows faded. |
| `children` | `ReactNode` | yes |  |

### SectionCard

A section of a page in a card: its title, what it is for, its actions, and its content, with the same spacing on every page. Its title names it for assistive technology.

```tsx
<SectionCard title="Sessions" lead="…">{list}</SectionCard>
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `title` | `ReactNode` | yes | Its title. |
| `label` | `string` | no | Its name for assistive technology, when its title holds more than a text, such as a way to change it. |
| `lead` | `ReactNode` | no | What it is for, under its title. |
| `icon` | `string` | no | An icon by its title. |
| `leading` | `ReactNode` | no | What goes by its title instead of an icon, such as its number. |
| `actions` | `ReactNode` | no | Its actions, by its title. |
| `dense` | `boolean` | no | Whether it is dense, as a card at the side of a page. |
| `children` | `ReactNode` | no |  |

### SelectionBar

What may be done with the rows chosen in a list: it shows only while some are, above the list, with how many they are, the actions they take together and a way to let them go.

```tsx
<SelectionBar count={2} label="Actions" message="2 chosen" clearLabel="Clear" onClear={clear}>…</SelectionBar>
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `count` | `number` | yes | How many rows are chosen; the bar shows only when some are. |
| `label` | `string` | yes | What the bar is, for assistive technology. |
| `message` | `string` | yes | How many are chosen, in words. |
| `clearLabel` | `string` | yes |  |
| `onClear` | `() => void` | yes |  |
| `children` | `ReactNode` | yes | The actions. |

### Tally

How much of a whole something has, as a thin bar with its number written beside it: how many people chose an option or gave an answer. Several of them, one under another, are compared at a glance, since all start and end together.

```tsx
<Tally value={12} total={30} label="Monday" text="12 · 40 %" />
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `value` | `number` | yes | How many it has. |
| `total` | `number` | yes | Of how many. |
| `label` | `string` | yes | What it counts, for assistive technology. |
| `text` | `string` | yes | Its number in words, such as `12 · 40 %`: what the bar tells, for whoever reads it. |

### ViewToggle

A choice among a few ways of showing the same thing (cards, a list), as one connected control of icons.

```tsx
<ViewToggle label="View" options={…} value="grid" onChange={…} />
```

| Prop | Type | Required | What it is |
| --- | --- | --- | --- |
| `label` | `string` | yes | What the choice is about. |
| `options` | `ViewOption[]` | yes | The ways of showing. |
| `value` | `string` | yes | The one chosen. |
| `onChange` | `(value: string) => void` | yes | Chooses one. |
