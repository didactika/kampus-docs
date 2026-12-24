---
title: Caching
description: Why a plugin rarely needs a cache, how to use the one of Kampus, and what it must never keep.
sidebar:
  order: 20
---

Most plugins do not need one. Before thinking of a cache:

1. **Look at the query.** An index is worth more than a cache and never gives old data. `explain (analyze, buffers)` says whether it is used.
2. **Look at how many there are.** Fifty queries of a millisecond are slower than one of five. Ask for the names of everybody at once.
3. **Move the work.** If a figure is expensive, compute it in a [job](/plugin-developers/apis/jobs/) or when something changes ([event](/plugin-developers/apis/events/)), and keep it in a table. That is how the totals of the grades work.

## The cache of Kampus

When none of that is enough, the [cache](/plugin-developers/types/cache/) is in the context of the services: in the memory of the process, in front of a shared one when the operator has it. Take it when you build [your service](/plugin-developers/apis/#a-service-of-your-own):

```rust
let cache: Arc<dyn kampus_cache::Cache> = context.service()?;
```

```rust
if let Some(found) = self.cache.get("widget_reading.ranking", &key).await? {
    return decode(&found);
}
let ranking = self.compute(course).await?;
self.cache
    .set("widget_reading.ranking", &key, encode(&ranking)?, Duration::from_secs(300))
    .await?;
```

- The namespace starts with the name of your plugin, so it never meets that of another.
- Put in the key everything the answer depends on: the scope, the language and, when it depends on who looks, the account. **Never** share what a person may see with another.
- An entry can disappear at any moment. If losing it changes the result, it belongs in a table.
- In each process a copy may live until its `ttl`, even after `delete`. Choose one you can live with.

`increment` counts in a window, to limit how often something is done, and `try_lock` makes one process do what several would.

## In the client

What several widgets ask for on the same page is asked once. `serverApi`, `currentAccount`, `requestI18n`, `requestTerms` and `listSizes` of the host package remember their answer **during the request**. For something of your own, do the same with React:

```ts
import { cache } from "react";
import { optional } from "@kampus/web/host";

/** The reading lists of the person, once per request. */
export const readingLists = cache(() => optional<ReadingList[]>("/widget_reading/lists", []));
```

Nothing is kept between requests. Two people never share an answer, and a change shows at the next load.

## In the memory of the server

A `static` or a field of the service with data of people is a mistake waiting to happen:

- With two servers, each one has its own version.
- A revoked permission or a deleted record stays alive until the restart.
- Without a limit, it grows until the process dies.

Only keep in memory what does not change while the process lives, such as something worked out from your own declarations.

## See also

[Performance checklist](/plugin-developers/quality/performance/)
