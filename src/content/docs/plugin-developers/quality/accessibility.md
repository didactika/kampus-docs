---
title: Accessibility checklist
description: Making a plugin that everybody can use, and how to check it with a keyboard and a screen reader.
sidebar:
  order: 5
---

Kampus meets WCAG 2.2 AA, and in many institutions that is the law. One widget that cannot be used with a keyboard breaks it for the whole page. The design system gives you the contrast, the focus and the roles; the rest is yours.

## Structure

- [ ] A widget is a `section` with a name: `<Card component="section" aria-labelledby={heading}>`.
- [ ] Its heading is an `h2`; the ones inside, `h3`. No level is skipped to get a size: the size is in `variant`.
- [ ] Lists are lists, and tables are tables, with their headers.
- [ ] The order of the code is the order in which it is read.

## Keyboard

- [ ] Everything that can be done with a mouse can be done with Tab, Enter, Space and the arrows.
- [ ] What can be pressed is a `Button` or a link. A `Box` with `onClick` does not exist for a keyboard.
- [ ] A button **does** something; a link **goes** somewhere.
- [ ] The focus is always seen. Do not remove it.
- [ ] When a dialog closes, the focus goes back to where it was. MUI's do it.
- [ ] When the row that had the focus is removed, the focus goes somewhere sensible.

## Names

- [ ] An icon that is alone has a name, on its button.
- [ ] Buttons that repeat in a list tell each other apart: "Remove Reading list", not five times "Remove".
- [ ] Every field has a visible label. A `placeholder` is not one.
- [ ] Errors are tied to their field. The components of `@kampus/ui` do it with `error`.

## What changes by itself

- [ ] The result of an action is announced. `useToast` does it.
- [ ] A count that changes when filtering is in an `aria-live="polite"`.
- [ ] Nothing moves, blinks or disappears without the person being able to stop it.

## Seeing

- [ ] Colour is never the only difference. A state has its word.
- [ ] Colours go in the [pairs of the theme](/plugin-developers/client/theming/#roles).
- [ ] With the text at 200%, nothing is cut or covered.
- [ ] At 320 pixels of width, it is not necessary to scroll sideways, except in a wide table.
- [ ] What must be pressed measures at least 24 by 24 pixels.
- [ ] Whoever asks for less motion gets less.

## Language

- [ ] Texts follow the [tone](/plugin-developers/client/translation/#how-to-write): short and clear.
- [ ] Directions are logical (`start`, `end`), for languages written from right to left.

## How to check it

1. **Put the mouse away.** Use your plugin from start to end only with the keyboard.
2. **Listen to it** with a screen reader: NVDA in Windows, VoiceOver in Mac, TalkBack in Android. Close your eyes.
3. **The automatic tests** of the client look at each page with [axe](https://github.com/dequelabs/axe-core): [how to run them](/plugin-developers/quality/testing/#in-a-real-browser). They find about a third of the problems. The other two, only you can.
