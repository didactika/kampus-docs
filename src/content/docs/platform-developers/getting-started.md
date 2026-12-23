---
title: Getting started
description: The development environment of Kampus, in Docker only.
sidebar:
  order: 1
---

Nothing but **Git** and **Docker** is needed on your machine. The repository's `compose.yaml` provides PostgreSQL 17 and a toolbox image with the pinned Rust toolchain (`rust-toolchain.toml`, 1.100.0), `cargo deny` and `cargo audit`: the same tools as CI.

```bash
git clone git@github.com:didactika/kampus.git
cd kampus
git switch release/0.1.0
docker compose up -d postgres s3 s3-buckets valkey   # PostgreSQL (localhost:55432), S3 (localhost:58333), Valkey (localhost:56379)
```

## Quality gates

Every pull request runs these checks in CI; run them locally before pushing:

```bash
docker compose run --rm rust cargo fmt --all
docker compose run --rm rust cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
docker compose run --rm rust cargo test --workspace --all-features --locked
docker compose run --rm rust cargo deny --all-features check
docker compose run --rm rust cargo audit
docker compose -f tools/docs-check/compose.yaml run --rm repo
docker compose -f tools/docs-check/compose.yaml run --rm check
docker compose -f tools/docs-check/compose.yaml run --rm openapi
docker run --rm -v "$PWD:/repo" -w /repo node:24-slim sh -c "npm ci && npm run check"
docker run --rm -v "$PWD:/repo" -w /repo mcr.microsoft.com/playwright:v1.65.1-noble sh -c "npm test && npm run build"
```

| Gate | What fails it |
| --- | --- |
| Formatting | Code not formatted by `rustfmt` |
| Clippy | Any warning, including an item without a documentation comment |
| Tests | Any failing test; tests run against PostgreSQL 17 |
| Licences and advisories | A dependency whose licence is not compatible with the AGPL (allowed: MIT, Apache-2.0, BSD, ISC, Zlib, BSL-1.0, CC0-1.0, Unicode-3.0, CDLA-Permissive-2.0, MPL-2.0, LGPL, GPL-3.0, AGPL-3.0), a known vulnerability, a yanked crate or an unknown source |
| Repository | A file without its header, a version that does not match the release branch, a malformed changelog, a pull request without its changelog entry, or a crate that breaks the dependency rules |
| Web client | A type error, a failing test, a component with an accessibility failure, or a build that does not end |
| Documentation | Broken links, diagrams that do not render, a foreign key to a later module, an invalid OpenAPI fragment |

Tests read the database from `KAMPUS_TEST_DATABASE_URL`, which the toolbox sets to a database of their own (`kampus_test`), so they never touch the one the server uses.

## Run Kampus

```bash
docker compose up -d --build server web   # the API at http://localhost:8100, the client at http://localhost:8101
curl localhost:8100/health/live           # the process is running
curl localhost:8100/health/ready          # the database answers and matches the build
docker compose logs -f server
```

Sign in to the client as `admin` with `kampus-development-password`. The mail that Kampus sends is at `http://localhost:58025`. To work on the client and see each change at once, run its [development server](/plugin-developers/start/environment/#the-development-server-of-the-client).

The development server creates the installation on its first start (`KAMPUS_SERVER_UPGRADE_ON_START=true`) and applies new upgrade steps every time you rebuild it.
