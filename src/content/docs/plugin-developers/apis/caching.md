---
title: Caching
description: Why a plugin rarely needs a cache, what it can use today, and what it must never keep.
sidebar:
  order: 20
---

:::caution[Status]
The [cache port](/plugin-developers/types/cache/) exists, and the server opens it, but it is **not in the context** that plugins receive. A plugin cannot use the shared cache yet.
:::

Most plugins do not need one. Before thinking of a cache:

1. **Look at the query.** An index is worth more than a cache and never gives old data. `explain (analyze, buffers)` says whether it is used.
2. **Look at how many there are.** Fifty queries of a millisecond are slower than one of five. Ask for the names of everybody at once.
3. **Move the work.** If a figure is expensive, compute it in a [job](/plugin-developers/apis/jobs/) or when something changes ([event](/plugin-developers/apis/events/)), and keep it in a table. That is how the totals of the grades work.

## In the client

What several widgets ask for on the same page is asked once. `currentAccount`, `requestI18n`, `catalogueOf` and `listSizes` of the host package remember their answer **during the request**. For something of your own, do the same with React:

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
