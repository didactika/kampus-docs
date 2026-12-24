---
title: Files
description: Receiving, keeping and serving files through an area of your plugin, without writing an upload.
sidebar:
  order: 15
---

`Files` receives every upload, checks its size and its real type, scans it, stores its content once, counts it in the quotas and serves it with a link that lasts a few minutes. A plugin declares an **area** and says who may read what is in it. The rest is done.

## Declaring an area

```rust
use kampus_access::Actor;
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
        let Some(actor) = Actor::reading(read.principal, read.viewing) else {
            return Ok(false);
        };
        read.services.service::<ReadingLists>()?.sees_cover(&actor, read.file).await
    })
}
```

| Field | Meaning |
| --- | --- |
| `max_size` | In bytes |
| `allowed_types` | Exact, or a family such as `image/*`. The type is read from the content; the name and what the browser says do not count |
| `upload_permission` | What a person needs in the scope the file is for |
| `readable` | **The only thing that decides who reads a file.** Answer `true` when they may read the record that owns it. In doubt, `false`. `Actor::reading` says who asks: a person, or a person [seeing the course as another role](/plugin-developers/quality/seen-as-another-role/) |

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

`UploadField` of the host does the three steps: people drop files or choose them, each shows its progress, goes on where it was when the connection is lost, and says why when it is refused. You receive the file and send its `id` to your route:

```tsx
<UploadField
  area="widget_reading.cover"
  scope={scope}
  label={t("widget_reading.cover.label")}
  accept="image/*"
  onUploaded={(file) => run(() => browserApi(`/widget_reading/lists/${list}/cover`, { method: "PUT", body: { file: file.id } }))}
/>
```

See [files in forms](/plugin-developers/client/forms/#files) for the rest: sending one without the field, its miniature and its link.

## When the plugin is uninstalled

`kampus-server uninstall` deletes the files of your areas with your tables. If people will want them, offer a way to take them out before.

## Common mistakes

| Mistake | Consequence |
| --- | --- |
| A `readable` that only asks whether somebody signed in | Any person of the campus reads the files of any course |
| A `readable` that looks at `read.principal` alone | Seen as another role, the course still gives the files the role may not read |
| Allowing `text/html` or `image/svg+xml` without a reason | They are served as downloads, but they are still a risk for whoever opens them |
| Attaching outside the transaction | A file without an owner, or a record that points to nothing |
| Receiving the bytes in a route of your own | No scan, no quota, no limit |

## See also

[Operations of files](/reference/http-api/#files) · [Files, for administrators](/administrators/files/)
