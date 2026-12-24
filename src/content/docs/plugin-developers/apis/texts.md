---
title: Texts on the server
description: Rich text, previews and the few texts the server writes for a person.
sidebar:
  order: 17
---

The server speaks in **codes**, and the client in **languages**. An error, a notification and a setting travel with a stable code; the text is in the `strings/` of the client half, in the language of each reader. So on the server you write English only in the `summary` fields of your declarations, for developers, operators and logs.

The exception is what leaves without the client: mail and push. The server takes their words from the same files, listed in `strings` of the descriptor; see [the texts of a notification](/plugin-developers/apis/notifications/#the-texts).

The texts of the client half are in [texts and translation](/plugin-developers/client/translation/).

## Text that people write

Keep it as they wrote it, trimmed and with a limit **in characters**, not in bytes: `ñ` is one character and two bytes.

```rust
let title = fields.title.trim().to_owned();
if title.is_empty() || title.chars().count() > TITLE_LIMIT {
    problems.push(FieldError::new("title", "length"));
}
```

React escapes what it shows, so plain text needs nothing else.

## Rich text

Kampus has **one** format of rich text: paragraphs, bold, italics, underline, strike, lists, quotes, code and links to the web or to an email address. Everything that people write with format goes through the same cleaner, both before it is kept and when it is shown:

```rust
use kampus_common::text::{plain_of_rich, preview, sanitise_rich};

let body = sanitise_rich(&fields.body);
if plain_of_rich(&body).trim().is_empty() {
    problems.push(FieldError::new("body", "required"));
}
let excerpt = preview(&plain_of_rich(&body), 120);
```

| Function | Does |
| --- | --- |
| `sanitise_rich(html)` | Keeps the elements of the format, and removes the rest: scripts, styles, frames, other links |
| `plain_of_rich(html)` | The text without format, for mail, push and previews |
| `preview(text, characters)` | The start of a text, cut without breaking a character |

**Never keep HTML that did not go through `sanitise_rich`.** The editor of the client is a convenience: anybody can send whatever they want to the API.

A setting of the kind `RichText` and a widget setting of that kind are cleaned for you.

## Searching

`kampus_identity` and `courses` search names without accents or capitals. For a search in your own table, `ilike` with a bound value is enough for thousands of rows. Escape `%` and `_` in what people write, or a search for `100%` finds everything.

## See also

[Rich text in the client](/plugin-developers/client/forms/#rich-text) · [Security checklist](/plugin-developers/quality/security/)
