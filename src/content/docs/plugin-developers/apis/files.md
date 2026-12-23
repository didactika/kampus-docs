---
title: Files
description: Receiving, keeping and serving files through an area of your plugin, without writing an upload.
sidebar:
  order: 15
---

`Files` receives every upload, checks its size and its real type, scans it, stores its content once, counts it in the quotas and serves it with a link that lasts a few minutes. A plugin declares an **area** and says who may read what is in it. The rest is done.

## Declaring an area

```rust
use kampus_module::{FileAreaDeclaration, FileRead, ReadFuture};

/// The area of the covers of reading lists.
pub const COVER_AREA: &str = "widget_reading.cover";

pub const FILE_AREAS: &[FileAreaDeclaration] = &[FileAreaDeclaration {
    code: COVER_AREA,
    summary: "The cover of a reading list",
    max_size: 5 * 1024 * 1024,
    allowed_types: &["image/png", "image/jpeg", "image/webp"],
    upload_permission: MANAGE,
    readable: cover_readable,
}];

/// A cover is seen by whoever sees its list.
fn cover_readable(read: FileRead<'_>) -> ReadFuture<'_> {
    Box::pin(async move {
        let Some(person) = read.principal else {
            return Ok(false);
        };
        read.services.service::<ReadingLists>()?.sees_cover(person, read.file).await
    })
}
```

| Field | Meaning |
| --- | --- |
| `max_size` | In bytes |
| `allowed_types` | Exact, or a family such as `image/*`. The type is read from the content; the name and what the browser says do not count |
| `upload_permission` | What a person needs in the scope the file is for |
| `readable` | **The only thing that decides who reads a file.** Answer `true` when they may read the record that owns it. In doubt, `false` |

## The way of a file

1. The client opens an upload in the area, for a scope, sends the content and completes it. It gets the identifier of a file that belongs to nobody yet; only the person who sent it can read it.
2. The client sends that identifier to **your** route.
3. Your service attaches it, in the transaction that links it with your record:

```rust
let mut tx = self.db.begin().await?;
self.files
    .attach_in(&mut tx, file, COVER_AREA, Some(person.as_uuid()))
    .await?;
// … update your table with the id of the file
if let Some(old) = replaced {
    self.files.detach_in(&mut tx, old).await?;
}
tx.commit().await.map_err(kampus_db::classify)?;
```

`attach_in` refuses a file of another area, one that somebody else sent, and one already attached. A file that nobody attaches is removed after a day, so an abandoned form leaves nothing behind.

In your table, keep the identifier with a foreign key to `files.file` and `Cascade`.

## Reading

The client asks for a link with `POST /files/files/{id}/url` and gets one that works for five minutes. Kampus calls your `readable` before giving it. Never keep a link: ask for one each time.

| Method of `Files` | Use |
| --- | --- |
| `read_content(id)` | The bytes, for a job of yours. It checks nothing |
| `store_for(area, scope, owner, name, (content, type))` | Keep a file you made, such as an export |
| `remove(id)` | Delete a file you made |
| `copy_attached_in(&mut tx, id, scope)` | A copy with its own life, without storing the content again |

## Uploading from the client

:::note[Status]
The components of the client that upload with a progress bar and crop pictures are not in the host package yet. A plugin sends its files with `fetch`, in the three steps above.
:::

```ts
const headers = { "Content-Type": "application/json", "X-Kampus": "1" };

const opened = await fetch("/api/v1/files/uploads", {
  method: "POST",
  headers,
  body: JSON.stringify({ area: "widget_reading.cover", scope, name: file.name, size: file.size }),
});
const upload = (await opened.json()) as { id: string };

await fetch(`/api/v1/files/uploads/${upload.id}`, {
  method: "PUT",
  headers: { "Content-Type": "application/octet-stream", "X-Kampus": "1" },
  body: file,
});

const completed = await fetch(`/api/v1/files/uploads/${upload.id}`, { method: "POST", headers });
const kept = (await completed.json()) as { id: string };
```

Check `ok` in each answer. The codes say why a file was refused (`files.too_large`, `files.type_not_allowed`, `files.infected`, `files.quota_exceeded`), and the person needs to know which.

## Common mistakes

| Mistake | Consequence |
| --- | --- |
| A `readable` that only asks whether somebody signed in | Any person of the campus reads the files of any course |
| Allowing `text/html` or `image/svg+xml` without a reason | They are served as downloads, but they are still a risk for whoever opens them |
| Attaching outside the transaction | A file without an owner, or a record that points to nothing |
| Receiving the bytes in a route of your own | No scan, no quota, no limit |

## See also

[Operations of files](/reference/http-api/#files) · [Files, for administrators](/administrators/files/)
