---
title: Mail adapters
description: The contract of the mail port, its errors and the conformance suite that proves an adapter.
sidebar:
  order: 13
---

The **mail port** sends plain text messages: invitations, confirmations, and the notifications people asked to receive by email. Without an adapter configured, messages go to the log of the server.

Kampus brings `kampus-mail-smtp`, for `smtp://` and `smtps://`. **Write another** to send through the API of a mail service, or to hand messages to another program. The [tutorial of adapters](/plugin-developers/tutorials/adapter/) builds a complete one.

| | |
| --- | --- |
| Folder | `crates/mail/adapters/<name>` |
| Crate | `kampus-mail-<name>` |
| Implements | `kampus_mail::Mailer` |
| Registers | `pub const ADAPTER: kampus_mail::Adapter` |
| Chosen with | `KAMPUS_MAIL_URL` |

## The contract

```rust
#[async_trait]
pub trait Mailer: Send + Sync + fmt::Debug {
    async fn send(&self, mail: &Mail) -> Result<()>;
    async fn check(&self) -> Result<()>;
}
```

`Mail` gives `to()`, `subject()` and `text()`, already checked when it was made: from 1 to 50 plain addresses, a subject of up to 200 characters on one line, and text with `\n` line ends.

| Answer | Code | Kampus |
| --- | --- | --- |
| `Ok(())` | | Considers it sent |
| `validation` | `mail.rejected` | Never tries again |
| `unavailable` | `mail.failed` | Tries again later; a notification, up to five times |

Telling the two failures apart is the most important thing an adapter does. A mailbox that does not exist is `mail.rejected`. A server that is down, a limit of messages per minute and a time limit are `mail.failed`.

## Options

An adapter **declares** the options it takes besides its address. The server refuses to start without one that is required, or with one in its file that no adapter declares, and never shows a `Secret`. The operator writes an option in the configuration file under `[mail]`, or in the environment as `KAMPUS_MAIL_<OPTION>`.

| Of `kampus-mail-smtp` | |
| --- | --- |
| `from` | The sender of every message. Required: declare it too, since every message needs one |
| `username`, `password` | The account of the mail server |

Yours may have others: see [the registration](/plugin-developers/tutorials/adapter/#2-the-registration).

## The proof

The suite needs to read what arrived. Implement `Inbox` for the test, and it checks that each message arrives once, dated, with its sender and all its recipients, that a subject never adds a header, and that text that is not ASCII is encoded:

```rust
kampus_mail::conformance::run(mailer.as_ref(), &inbox).await;
```

## Checklist

1. The suite passes against a real server.
2. The password is not in `Debug`, in errors or in logs. Neither is the text of a message.
3. There is a time limit to talk to the service.
4. Permanent and passing failures are told apart, with a test for each.
