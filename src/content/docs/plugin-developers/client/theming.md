---
title: Themes and colours
description: Using the colours of the campus by their role, in light and in dark, without writing any.
sidebar:
  order: 3
---

Each campus, category or course can have its theme: its colours, its type, how round the corners are, how dense the page is. The person chooses light or dark. A plugin that names **roles** instead of colours is right in all of them without doing anything.

## Roles

| Role | For |
| --- | --- |
| `primary` | What is chosen, active, or the main action; links |
| `secondary` | Quieter actions |
| `accent` | Highlights |
| `error`, `success`, `warning`, `info` | It fails or removes, it is done, it needs attention, it informs |
| `text.primary`, `text.secondary` | Text, and quieter text |
| `background.paper`, `background.default` | A card, and the page |
| `divider` | Lines |
| `brand` | The bar of the brand. Rarely in a plugin |

Each colour has four parts: `main`, `contrastText` (what is read on it), `container` (a soft background) and `onContainer` (what is read on that).

```tsx
<Box sx={{ bgcolor: "primary.container", color: "primary.onContainer", borderRadius: 2, p: 2 }}>…</Box>
<Typography color="text.secondary">…</Typography>
```

Use them **in pairs**: `container` with `onContainer`, `main` with `contrastText`. The server works the pairs out so that they can be read, whatever colours a campus chooses. If you mix them, nobody guarantees it.

## In CSS

Everything is also a CSS variable, for what `sx` does not reach:

```tsx
sx={{ background: "color-mix(in srgb, var(--k-palette-primary-main) 12%, transparent)" }}
```

`--k-palette-<colour>-<part>`, and the surfaces as `--k-palette-surface-containerLow`, `container`, `containerHigh`.

:::caution
Do not read the palette with `useTheme().palette.primary.main` to build a style. That is the value of one scheme; the variable changes when the person goes from light to dark.
:::

## Type, corners and density

- **Text**: MUI's `variant` (`body1`, `body2`, `caption`, `h4`…). Never a size in pixels: a campus may choose larger text, and so may a person.
- **Corners**: those of the component. If you need them, `borderRadius: 2` counts in the radius of the theme.
- **Density**: the components know. Do not fix the height of a button or a field.
- **Motion**: short, and only when it explains something. Inside `"@media (prefers-reduced-motion: reduce)"`, remove yours.

## Data in colour

In a graph, start with `primary`, `accent`, `info`, `success` and `warning`, in that order, and tell the series apart also by their shape or their label. Around one in twelve men does not tell some of them apart.

## Trying it

1. Light and dark, with the button of the bar.
2. Another theme: in **Administration › Appearance › Theme**, a very light and a very dark main colour, corners at 0 and the compact density.
3. The text of the browser at 200%.

If something is not right in one of them, look for a written colour or a height in pixels.

## See also

[The theme, for administrators](/administrators/customisation/#theme) · [Design system](/plugin-developers/client/design-system/)
