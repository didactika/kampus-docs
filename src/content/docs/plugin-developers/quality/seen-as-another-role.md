---
title: Seen as another role
description: What a plugin does, and what it must not do, so that a course seen as another role shows what that role sees and changes nothing.
sidebar:
  order: 6
---

A teacher can look at their course [as a learner sees it](/teachers/people-and-rules/#viewing-as-a-learner), and an administrator at a category as any role that takes part in it. For an hour at most, that browser reads everything inside the course as the role would, and changes nothing. Your plugin is part of what they look at.

Nearly all of it is done for you. Kampus keeps the view with the session, checks permissions as the role, refuses changes and shows a bar over the page. A plugin breaks it in four ways, and this page is about them.

## Pass the actor on

In a request made while seeing as another role, `caller.actor` is `Actor::ViewAs(person, view)`. Every service of Kampus understands it, so give it as it comes:

```rust
let module = activities.available_module(&caller.actor, id, &services).await?;
let allowed = access.check(&caller.actor, RESULTS_VIEW, module.scope).await?.allowed;
```

The mistake is to take the person out of it and build another actor:

```rust
// Asks what the teacher may do as themselves, and shows it to "the learner".
let actor = Actor::Principal(account);
```

`Actor::Principal(account)` is for jobs and listeners, where nobody is looking.

### Files

The question your [file area](/plugin-developers/apis/files/) receives carries two identifiers, the person and the view. `Actor::reading` makes the actor from them, and gives `None` for a visitor:

```rust
fn cover_readable(read: FileRead<'_>) -> ReadFuture<'_> {
    Box::pin(async move {
        let Some(actor) = Actor::reading(read.principal, read.viewing) else {
            return Ok(false);
        };
        read.services.service::<ReadingLists>()?.sees_cover(&actor, read.file).await
    })
}
```

A `readable` that looks only at `read.principal` gives a guest's view the files of the teacher.

## A role is nobody

There is no learner behind the view, so there are no answers, attempts or grades of "the learner" to show. When you look for what belongs to the caller, treat the view as a visitor: nothing is theirs.

```rust
const fn person(actor: &Actor) -> Option<PrincipalId> {
    match actor {
        Actor::Principal(principal) => Some(*principal),
        Actor::Visitor(_) | Actor::ViewAs(..) => None,
    }
}
```

Never fill the gap with the data of a real learner, nor with that of the person who looks. The same view then has to read well empty, which a learner who has just arrived sees too.

## Read with GET, change with the rest

While somebody sees as another role, the server refuses every method but `GET` in every module, yours included, with `403` and the code `access.view_as_read_only`. You write nothing for it, but two things depend on you:

- **A `GET` keeps nothing.** A visit noted or a counter raised while answering a read would be the only change that gets through.
- **A `POST` that only reads says so.** A search whose question does not fit in an address is refused like any change, unless its operation is declared:

```rust
Operation::post("/lists/search", "Search the reading lists")
    .body::<Search>()
    .returns::<Vec<List>>()
    .while_viewing(),
```

Use `while_viewing` only for what leaves no trace.

## In the client

What reads on the server with `serverApi` is already read as the role. In the browser, `useViewing` says whether the page is seen as another role:

```tsx
import { browserApi, useViewing } from "@kampus/web/host/client";

const viewing = useViewing();
useEffect(() => {
  if (viewing) return;
  void browserApi(`/activity_reading/lists/${list}/opened`, { method: "POST" });
}, [list, viewing]);
```

| Your component | What it does |
| --- | --- |
| Writes by itself: saves a draft, notes that something was opened | Asks `useViewing` first, and does not |
| Has a button that changes something | Shows it as the role sees it. When it is pressed, `useAction` and `explain` say that nothing can be changed. Disable it with `useViewing` if a long form would be lost |
| Receives files with `UploadField` | Nothing. The field takes no file and says why |
| Shows the name of the caller, with `currentAccount` | It is still the person who looks, not the role. Do not use it to decide what is shown |

Do not draw a warning of your own: the bar is on every page.

The [page of an activity](/plugin-developers/types/activity/#the-page-of-an-activity) follows the same rules: the visit is not noted, and an activity whose conditions the role does not meet shows what is needed instead of your view.

## Proving it

`cargo test -p kampus-server` asks every route of the build, with your plugin inside, while seeing as another role, and fails when one that changes something is not refused. What your routes **show** is for a test of yours. Start the view with `POST /access/scopes/{scope}/view-as` and the role, and read what a learner may not see:

1. As the role that may, and it is there.
2. Seen as a learner, and it is not.
3. Seen as a guest in a course that is not open to guests: `not_found`.

Then look at it. Open a course with your plugin, press **View as** and go through it as a learner.

## Checklist

- [ ] No route builds `Actor::Principal` from the caller.
- [ ] Every `readable` uses `Actor::reading`.
- [ ] No `GET` writes, and `while_viewing` is only on what reads.
- [ ] Nothing is written by itself without asking `useViewing`.
- [ ] The view reads well without the data of anybody.

## See also

[Access and permissions](/plugin-developers/apis/access/) · [Security checklist](/plugin-developers/quality/security/) · [View as, for administrators](/administrators/roles-and-permissions/#view-as)
