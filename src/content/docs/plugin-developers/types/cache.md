---
title: Cache adapters
description: The contract of the cache port, with entries, counters and locks, and the behaviour its suite asks for.
sidebar:
  order: 4
---

The **cache port** holds what is cheap to lose: entries with an expiry, counters in a window and locks with a lease. Nothing in it is the only copy of anything.

Every process has an in-process cache (`kampus-cache-moka`). When `KAMPUS_CACHE_URL` names a shared one, Kampus puts the first in front of the second. `kampus-cache-redis` serves Redis and Valkey. **Write another** for a different shared cache.

| | |
| --- | --- |
| Folder | `crates/cache/adapters/<name>` |
| Crate | `kampus-cache-<name>` |
| Implements | `kampus_cache::Cache` |
| Registers | `pub const ADAPTER: kampus_cache::Adapter` |
| Chosen with | `KAMPUS_CACHE_URL` |
| Options passed on | None |

## The contract

```rust
#[async_trait]
pub trait Cache: Send + Sync + fmt::Debug {
    fn shared(&self) -> bool;
    async fn get(&self, namespace: &str, key: &str) -> Result<Option<Bytes>>;
    async fn set(&self, namespace: &str, key: &str, value: Bytes, ttl: Duration) -> Result<()>;
    async fn delete(&self, namespace: &str, key: &str) -> Result<()>;
    async fn increment(&self, namespace: &str, key: &str, window: Duration) -> Result<u64>;
    async fn try_lock(&self, namespace: &str, key: &str, lease: Duration) -> Result<Option<LockToken>>;
    async fn unlock(&self, namespace: &str, key: &str, token: &LockToken) -> Result<bool>;
    async fn check(&self) -> Result<()>;
}
```

| Method | What the suite asks |
| --- | --- |
| `shared` | `true` only when every instance of Kampus sees the same entries. Answering `true` for a local cache breaks an installation with two instances |
| `get`, `set`, `delete` | Namespaces are separate. An entry disappears after its `ttl`. Deleting a missing one succeeds |
| `increment` | Starts at 1, and starts again when the window that began with its **first** increment ends. It must be atomic |
| `try_lock` | `None` when somebody holds the lock. The lock frees itself after the lease |
| `unlock` | Only the holder releases it: compare the token and delete in one step |

Build the full key with `kampus_cache::entry_key(namespace, key)`, which checks both, and put the `prefix` of the settings in front: two installations may share one cache.

## The proof

`kampus_cache::conformance::run(cache.as_ref(), "a-namespace-of-this-run")`, against the real cache.

## Checklist

1. The suite passes against the real cache.
2. Counters and locks are atomic when two processes compete.
3. The prefix of the installation is in every key.
4. A cache that is down answers `unavailable` quickly, and does not hold every request until a long time limit.

See also [caching](/plugin-developers/apis/caching/), about what plugins may use.
