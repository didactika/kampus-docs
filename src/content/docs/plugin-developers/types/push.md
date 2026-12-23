---
title: Push adapters
description: The contract of the push port, which delivers short messages to the browsers and phones of a person.
sidebar:
  order: 14
---

The **push port** hands a short message to the push service of a browser or phone that a person allowed. Kampus brings `kampus-push-webpush`, which speaks Web Push with VAPID keys to every modern browser. **Write another** if your institution must send through a gateway of its own.

| | |
| --- | --- |
| Folder | `crates/push/adapters/<name>` |
| Crate | `kampus-push-<name>` |
| Implements | `kampus_push::Pusher` |
| Registers | `pub const ADAPTER: kampus_push::Adapter` |
| Chosen with | `KAMPUS_PUSH_URL` |

## The contract

```rust
#[async_trait]
pub trait Pusher: Send + Sync + fmt::Debug {
    async fn push(&self, device: &Device, payload: &[u8]) -> Result<Outcome>;
    fn public_key(&self) -> String;
}
```

`Device` is what the browser gave when the person allowed push: the `endpoint` of its push service and two keys, `p256dh` and `auth`. The message must travel **encrypted for that device**, so the push service cannot read it.

| Answer | Means |
| --- | --- |
| `Ok(Outcome::Delivered)` | The push service took it |
| `Ok(Outcome::Gone)` | The device no longer exists, and Kampus forgets the subscription. It is not a failure |
| `validation`, `push.invalid` | The keys or the address cannot be used, or the service refuses the message for good |
| `validation`, `push.too_large` | More than `MAX_PAYLOAD` (3000) bytes. Call `check_payload` first |
| `unavailable`, `push.failed` | Not now: Kampus tries again |

`public_key` is the key that browsers subscribe with, P-256 in base64url. If it changes, every subscription is lost, so it must come from the configuration and never be made at the start.

## Options

An adapter **declares** the options it takes besides its address. The server refuses to start without one that is required, or with one in its file that no adapter declares, and never shows a `Secret`. The operator writes an option in the configuration file under `[push]`, or in the environment as `KAMPUS_PUSH_<OPTION>`.

| Of `kampus-push-webpush` | |
| --- | --- |
| `vapid_private_key` | The key of the installation. Required, and a secret |
| `subject` | Whom push services contact, `mailto:` or `https:`. Required |

Yours may have others: see [the registration](/plugin-developers/tutorials/adapter/#2-the-registration).

## The proof

The suite talks to a push service of yours that holds the private key of each device and decrypts what it receives (the trait `PushService`). It has to offer four devices: one that works, one that is gone, one that refuses and one that is busy.

```rust
kampus_push::conformance::run(pusher.as_ref(), &service).await;
```

## Checklist

1. The suite passes, including the largest message.
2. The address of a device comes from a browser, that is, from outside. Connect only to `https`, and never to private addresses.
3. The private key does not appear in `Debug`, errors or logs.
