---
title: Forms and editable texts
description: Fields, errors, saving, rich text, and settings that are written on the widget itself.
sidebar:
  order: 5
---

## Texts edited in place

When the text belongs to the widget, as a title or a message, there is no need for a form. Declare a setting and show it with `EditableText`:

```tsx
<EditableText
  setting="heading"
  value={settings["heading"]}
  fallback={t("widget_agenda.name")}
  variant="h4"
  component="h2"
/>
```

The reader sees the text in their language. Whoever arranges the page writes it there, with the same look, and with a list of languages when the setting is `translatable`.

| Prop | Meaning |
| --- | --- |
| `setting` | The key of the setting |
| `value` | Its value as it came, without translating |
| `fallback` | What is shown when it is empty |
| `placeholder` | What is shown while it is written and empty; `fallback` without it |
| `variant`, `component`, `id`, `sx` | As in MUI's `Typography` |

`EditableRichText` does the same with a `RichText` setting.

## Fields

`TextField`, `SelectField` and `MultiSelectField` of `@kampus/ui`. The label is always visible, above the field, and the help and the error are under it:

```tsx
<TextField
  name="url"
  type="url"
  label={t("widget_bookmarks.url")}
  hint={t("widget_bookmarks.url.hint")}
  error={wrong.includes("url") ? t("widget_bookmarks.url.invalid") : undefined}
  required
/>
```

`width` (`number`, `short`, `medium`, `long`, `full`) says how much is expected: a field for a year as wide as the page confuses.

For yes or no, MUI's `Switch` if it applies at once, and `Checkbox` if it waits for a button.

## Sending

The [panel of the tutorial](/plugin-developers/tutorials/plugin-with-data/#11-the-screen) is a complete form. Its pattern:

1. A real `<form>` with `onSubmit`, so that the Enter key works.
2. `noValidate`: the errors are yours, in the language of the campus, and not those of the browser.
3. Send, with the button `busy`. The **server** validates; checking also before is a courtesy, not a defence.
4. If fields fail, the error goes under each. If something else fails, a toast.
5. If it went well, say it, and leave the form ready for the next one or close it.

What the person wrote is **never** lost because of an error.

## Changes that wait

When a form changes several things that are saved together, `ChangesBar` appears at the foot while there is something to save, without moving the page. Its texts come from you:

```tsx
<ChangesBar
  open={changes > 0}
  message={t("widget_example.changes", { n: changes })}
  label={t("widget_example.changes.bar")}
  saveLabel={t("widget_example.save")}
  discardLabel={t("widget_example.discard")}
  onSave={save}
  onDiscard={discard}
  busy={saving}
/>
```

## Removing

```tsx
<ConfirmDialog
  open={asking}
  title={t("widget_example.remove.title", { title })}
  confirmLabel={t("widget_example.remove")}
  cancelLabel={t("widget_example.cancel")}
  onConfirm={remove}
  onClose={() => setAsking(false)}
>
  {t("widget_example.remove.body")}
</ConfirmDialog>
```

The title asks, the body says what is lost and what stays, and the button says the action. If it can be undone or costs nothing to repeat, as removing a bookmark, do not ask.

## Rich text

```tsx
import { RichText, RichTextEditor } from "@kampus/web/host/client";

<RichTextEditor value={html} onChange={setHtml} label={t("widget_example.body")} />
<RichText html={post.body} />
```

The editor writes the [one format](/plugin-developers/apis/texts/#rich-text) of Kampus. Your service must clean it with `sanitise_rich` when it arrives, and only what was cleaned can be given to `RichText`.

`registerEditorExtension` adds a button to the toolbar:

```tsx
registerEditorExtension({
  name: "widget_example.uppercase",
  buttons: [
    {
      name: "uppercase",
      icon: "format_bold",
      label: "widget_example.uppercase",
      active: () => false,
      run: (editor) => {
        const { from, to } = editor.state.selection;
        editor.chain().focus().insertContent(editor.state.doc.textBetween(from, to).toUpperCase()).run();
      },
    },
  ],
});
```

:::note[Status]
The button appears only on the pages that load the code of your plugin. The editor extensions of Tiptap cannot be imported by a plugin yet, so for now a button can combine what the editor already knows.
:::

## Settings of the plugin

Do not build a page for them. Declare them as [settings](/plugin-developers/apis/settings/), and the administration draws it.
