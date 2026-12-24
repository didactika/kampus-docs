---
title: Malware scanning adapters
description: The contract of the scanning port, which looks at every upload before it is kept.
sidebar:
  order: 15
---

The **scanning port** looks at each upload before Kampus keeps it. When it finds malware, nothing is stored and the person is told. Without a scanner configured, files are kept and marked as not scanned.

Kampus brings `kampus-scan-clamd`, for the daemon of ClamAV. **Write another** for the scanner your institution uses.

| | |
| --- | --- |
| Folder | `crates/scan/adapters/<name>` |
| Crate | `kampus-scan-<name>` |
| Implements | `kampus_scan::Scanner` |
| Registers | `pub const ADAPTER: kampus_scan::Adapter` |
| Chosen with | `KAMPUS_SCAN_URL` |

## The contract

```rust
#[async_trait]
pub trait Scanner: Send + Sync + fmt::Debug {
    async fn scan(&self, content: Bytes) -> Result<Verdict>;
    async fn check(&self) -> Result<()>;
}
```

`Verdict` is `Clean` or `Infected(name)`, with the name the scanner gives to what it found.

**When in doubt, fail.** If the scanner cannot be reached or does not finish, answer `unavailable`. Kampus then does not keep the content. Answering `Clean` because the scanner was busy lets malware in and nobody ever knows.

## Options

An adapter **declares** the options it takes besides its address. The server refuses to start without one that is required, or with one in its file that no adapter declares, and never shows a `Secret`. The operator writes an option in the configuration file under `[scan]`, or in the environment as `KAMPUS_SCAN_<OPTION>`.

`kampus-scan-clamd` takes everything from its address.

Yours may have others: see [the registration](/plugin-developers/tutorials/adapter/#2-the-registration).

## The proof

`kampus_scan::conformance::run(scanner.as_ref())` asks for a clean text, the standard test file of the antivirus industry (`kampus_scan::EICAR`, harmless), an empty content and one of 3 MB.

A scanner such as ClamAV takes minutes to load its signatures. Start it with its own health check, and wait for it before the test.

## Checklist

1. The suite passes against the real scanner.
2. Large content is sent in parts, within the limits of the scanner.
3. Every failure is `unavailable`, never `Clean`.
4. The content does not appear in a log.
