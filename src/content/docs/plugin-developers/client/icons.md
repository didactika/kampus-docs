---
title: Icons
description: Using the icons of the design system by name, bringing one of your own, and saying what they mean.
sidebar:
  order: 4
---

Icons are used **by name**, and there are [more than a hundred](/reference/icons/), from Material Symbols:

```tsx
import { Icon } from "@kampus/ui";

<Icon name="event" />
<Icon name="delete" size="small" />
<Icon name="verified" label={t("widget_example.verified")} />
```

The icon takes the colour of the text around it. Sizes are `small`, `medium` and `large`. A name also goes in the `icon` of a `Button`, an `IconTile`, an `EmptyState` and in the declaration of a widget or an outline.

A theme may replace any icon by its name, so never paste the drawing.

## One meaning, one icon

| Icon | Always means |
| --- | --- |
| `delete` | Removes, in the danger tone |
| `edit` | Changes |
| `add` | Adds |
| `visibility`, `visibility_off` | Shows, hides |
| `info` | More about something |
| `settings`, `tune` | Configures |
| `history` | Versions and changes |

Do not use one of these for something else, nor another icon for the same.

## An icon that is not there

First look for one that says it. If there is none, define yours, with a name that starts with that of the plugin:

```tsx
"use client";

import { defineIcons, Icon } from "@kampus/ui";

defineIcons({
  "widget_example.compass":
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -960 960 960"><path d="…"/></svg>',
});
```

- In a file with `"use client"`, outside the component. There it is defined both on the server and in the browser.
- Take it from Material Symbols, rounded, weight 400, so it goes with the others. Its licence (Apache 2.0) allows it.
- Only the path, in one colour, without `fill`: the component gives it that of the text.

In the **declaration** of a widget or an outline use an icon of the design system. The list where people choose widgets does not load your code, so it would not find yours.

## Saying what it means

- With a text beside it, the icon is decoration. Give it no `label`, and screen readers will skip it.
- Alone, it needs a name. In an `IconButton`, the `aria-label` goes on the **button**, and a `Tooltip` shows it to whoever sees it.
- An icon never replaces a word that people might not guess.
