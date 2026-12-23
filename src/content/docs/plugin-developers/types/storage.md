---
title: Storage adapters
description: The contract of the file storage port, the behaviour its suite asks for, and how an adapter is chosen.
sidebar:
  order: 11
---

The **storage port** keeps the content of every file: uploads, pictures, exports. Kampus stores each content once, under a key made from its SHA-256, and keeps who may read it in the database. So a store only has to keep bytes.

Kampus brings `kampus-storage-opendal`, which serves `file://` (a disk) and `s3://` (Amazon S3 and any compatible store). **Write another** for a store that speaks neither.

| | |
| --- | --- |
| Folder | `crates/storage/adapters/<name>` |
| Crate | `kampus-storage-<name>` |
| Implements | `kampus_storage::Storage` |
| Registers | `pub const ADAPTER: kampus_storage::Adapter` |
| Chosen with | `KAMPUS_STORAGE_URL` |

## The contract

```rust
#[async_trait]
pub trait Storage: Send + Sync + fmt::Debug {
    fn capabilities(&self) -> Capabilities;
    async fn put(&self, key: &StorageKey, data: Bytes, sha256: [u8; 32]) -> Result<()>;
    async fn get(&self, key: &StorageKey) -> Result<Bytes>;
    async fn get_range(&self, key: &StorageKey, range: Range<u64>) -> Result<Bytes>;
    async fn head(&self, key: &StorageKey) -> Result<Option<ObjectInfo>>;
    async fn delete(&self, key: &StorageKey) -> Result<()>;
    async fn copy(&self, from: &StorageKey, to: &StorageKey) -> Result<()>;
    async fn presign_read(&self, key: &StorageKey, ttl: Duration, headers: &ReadHeaders) -> Result<Option<String>>;
    async fn check(&self) -> Result<()>;
}
```

| Method | What the suite asks |
| --- | --- |
| `put` | Refuses content that does not match its hash (`validation`, `storage.hash_mismatch`) and stores nothing. A blob appears only once it is complete. Writing the same again is harmless. Empty blobs are allowed. Call `kampus_storage::verify` before storing |
| `get`, `get_range` | `not_found` when there is no blob |
| `head` | `None` when there is no blob, never an error |
| `delete` | Deleting what does not exist succeeds |
| `copy` | `not_found` when the source is missing |
| `presign_read` | `Some(url)` exactly when `capabilities().presign_read` is true. The address must be one that **browsers** reach |
| `check` | Fails when the store does not answer. The readiness of the server depends on it |

When the store cannot be reached, answer `unavailable`: the work is tried again. `not_found` would mean that the file is lost.

## Signing links

When an adapter signs links, browsers download from the store and Kampus is spared the traffic. The headers it receives carry the type and the disposition of the file: the store must answer with them, because they are what stops an uploaded web page from running as part of the site.

An adapter that cannot sign answers `Capabilities::default()` and `Ok(None)`, and Kampus serves the content itself.

## Options

An adapter **declares** the options it takes besides its address. The server refuses to start without one that is required, or with one in its file that no adapter declares, and never shows a `Secret`. The operator writes an option in the configuration file under `[storage]`, or in the environment as `KAMPUS_STORAGE_<OPTION>`.

| Of `kampus-storage-opendal` | |
| --- | --- |
| `s3_endpoint`, `s3_region` | Where the store is |
| `s3_access_key_id`, `s3_secret_access_key` | Its keys, both secrets |
| `public_url` | The address browsers reach the store at |

Yours may have others: see [the registration](/plugin-developers/tutorials/adapter/#2-the-registration).

## The proof

```rust
#[tokio::test]
async fn the_store_conforms() {
    let storage = kampus_storage::open(&[kampus_storage_example::ADAPTER], settings()).await.unwrap();
    kampus_storage::conformance::run(storage.as_ref(), "a-prefix-of-this-run").await;
}
```

Run it against the real store, started in Docker, not against an imitation.

## Moving an installation

`kampus-server copy-storage` copies every file to another store and checks each by its hash, so an operator can move to your adapter without losing anything.

## Checklist

1. The conformance suite passes against the real store.
2. No key, secret or signed address appears in a log, in `Debug` or in an error.
3. A slow store has a time limit, and a failure of the network is `unavailable`.
4. A large file does not need several copies of itself in memory.
5. `version.toml` says which releases of Kampus it works with.

See also: [the tutorial of adapters](/plugin-developers/tutorials/adapter/) and [files](/plugin-developers/apis/files/), what plugins use.
