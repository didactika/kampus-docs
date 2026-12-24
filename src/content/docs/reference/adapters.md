---
title: Adapters
description: Every adapter of Kampus, the addresses it serves and the options it takes in the configuration.
sidebar:
  order: 9
---

<!-- Generated from the declarations of Kampus 0.1.0; do not edit. -->

An adapter connects Kampus to a service. The operator chooses one for each port by the scheme of its address; a **secret** never shows in the logs. How to write one is in [the tutorial of adapters](/plugin-developers/tutorials/adapter/).

## Cache

Chosen by the address in `cache.url`, or `KAMPUS_CACHE_URL`.

### `cache_moka`

In-process cache adapter of Kampus on moka. Serves `memory://`.

| Option | In the environment | What it is | Kind | Required |
| --- | --- | --- | --- | --- |
| `cache.max_entries` | `KAMPUS_CACHE_MAX_ENTRIES` | The entries the in-process cache holds at most; 100000 when absent | text | no |

### `cache_redis`

Shared cache adapter of Kampus on Redis or Valkey. Serves `redis://`, `rediss://`, `valkey://`. It takes no options besides its address.

## Mail

Chosen by the address in `mail.url`, or `KAMPUS_MAIL_URL`.

### `mail_smtp`

Mail adapter of Kampus for SMTP servers, in the clear, with STARTTLS or over TLS. Serves `smtp://`, `smtps://`.

| Option | In the environment | What it is | Kind | Required |
| --- | --- | --- | --- | --- |
| `mail.from` | `KAMPUS_MAIL_FROM` | The sender of every message: Kampus &lt;no-reply@example.org> | text | yes |
| `mail.username` | `KAMPUS_MAIL_USERNAME` | The account to sign in to the mail server with | text | no |
| `mail.password` | `KAMPUS_MAIL_PASSWORD` | The password of that account | secret | no |

## Push

Chosen by the address in `push.url`, or `KAMPUS_PUSH_URL`.

### `push_webpush`

Push adapter of Kampus for the push services of browsers, with Web Push encryption and VAPID. Serves `webpush://`.

| Option | In the environment | What it is | Kind | Required |
| --- | --- | --- | --- | --- |
| `push.vapid_private_key` | `KAMPUS_PUSH_VAPID_PRIVATE_KEY` | The VAPID key of the installation, from kampus-server push-key | secret | yes |
| `push.subject` | `KAMPUS_PUSH_SUBJECT` | Who push services contact: mailto: or https: | text | yes |

## Scan

Chosen by the address in `scan.url`, or `KAMPUS_SCAN_URL`.

### `scan_clamd`

Malware scanning adapter of Kampus for ClamAV's clamd, over TCP. Serves `clamd://`. It takes no options besides its address.

## Storage

Chosen by the address in `storage.url`, or `KAMPUS_STORAGE_URL`.

### `storage_opendal`

File storage adapters of Kampus on Apache OpenDAL: local disk and S3-compatible stores. Serves `file://`, `s3://`.

| Option | In the environment | What it is | Kind | Required |
| --- | --- | --- | --- | --- |
| `storage.s3_endpoint` | `KAMPUS_STORAGE_S3_ENDPOINT` | The endpoint of an S3-compatible store | url | no |
| `storage.s3_region` | `KAMPUS_STORAGE_S3_REGION` | The region of the S3 store | text | no |
| `storage.s3_access_key_id` | `KAMPUS_STORAGE_S3_ACCESS_KEY_ID` | The access key of the S3 store | secret | no |
| `storage.s3_secret_access_key` | `KAMPUS_STORAGE_S3_SECRET_ACCESS_KEY` | The secret key of the S3 store | secret | no |
| `storage.public_url` | `KAMPUS_STORAGE_PUBLIC_URL` | The address browsers reach the S3 store at; it then serves files that cannot run itself | url | no |
