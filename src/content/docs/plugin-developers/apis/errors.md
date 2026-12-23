---
title: Errors
description: The kinds of error, their codes and fields, and how each one reaches the person.
sidebar:
  order: 4
---

Every operation returns `kampus_common::Result<T>`. Its error has a **kind**, which decides how clients behave, a stable **code**, which says what happened, and, for a wrong form, the **fields** that fail. You never write a message for a person in the server: the client has the texts, in every language.

## Kinds

| Kind | HTTP | When |
| --- | --- | --- |
| `Validation` | 422 | What was sent is wrong. Say every field at once |
| `Unauthenticated` | 401 | Nobody proved who they are |
| `PermissionDenied` | 403 | They may not |
| `NotFound` | 404 | It does not exist, **or they may not know that it does** |
| `Conflict` | 409 | It is right in itself, but not now: repeated, full, archived |
| `PreconditionFailed` | 412 | Somebody changed it since it was read |
| `RateLimited` | 429 | Too many attempts |
| `Unavailable` | 503 | A dependency fails now, and trying again may work |
| `Internal` | 500 | It should never happen. The person gets only the id of the request |

## Making one

```rust
Err(Error::not_found("widget_bookmarks.bookmark_not_found"))

Err(Error::conflict("widget_bookmarks.limit_reached").with_param("limit", limit.to_string()))

Err(Error::validation(
    "widget_bookmarks.bookmark_invalid",
    vec![FieldError::new("url", "url"), FieldError::new("title", "length")],
))

Err(Error::unavailable("mail.failed").with_source(error))
```

- **The code** is `<component>.<what>`. Clients and integrations depend on it: once released, it does not change.
- **A field error** names the field as the caller sent it, and the rule it breaks (`required`, `length`, `range`, `format`, `one_of`…).
- **Parameters** are values for the text of the client, such as the limit. They reach the person, so put nothing private in them.
- **The source** is for the logs, and never leaves the server.

Failures of the database become errors with `kampus_db::classify`:

| Failure | Error |
| --- | --- |
| A natural key is repeated | `conflict`, `db.unique_violation` |
| A reference is missing, or still used | `conflict`, `db.foreign_key_violation` |
| A check or a required column fails | `validation`, `db.check_violation`, `db.not_null_violation` |
| A deadlock or a serialisation failure | `unavailable`, `db.retry` |

## What a client receives

`application/problem+json` (RFC 9457):

```json
{
  "type": "https://kampus.didactika.org/problems/validation",
  "title": "validation",
  "status": 422,
  "code": "widget_bookmarks.bookmark_invalid",
  "params": {},
  "fields": [{ "field": "url", "rule": "url" }, { "field": "title", "rule": "length" }],
  "request_id": "01a2a367-c4fc-7484-a1d9-e2b7467a0c6a"
}
```

The `request_id` is also in the logs of the server. How to show it is in [reading and changing data](/plugin-developers/client/data/#when-the-api-refuses).

## In a job or a listener

An error is a failed attempt, and it is tried again later. Return an error when trying again may help. When it never will, for example because the course no longer exists, finish with `Ok(())`: the work has nothing left to do.

## Common mistakes

| Mistake | Better |
| --- | --- |
| `unwrap()` or `expect()` | `?` with an error. The linter refuses them outside tests |
| `Internal` for something a person can cause | `Validation` or `Conflict`, with a code the client can explain |
| Stopping at the first wrong field | Gather them all; the person corrects once |
| `PermissionDenied` for a record of someone else | `NotFound`, which does not confirm that it exists |
