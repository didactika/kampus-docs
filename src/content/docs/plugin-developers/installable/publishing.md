---
title: Signing and publishing
description: Your key, the package, what to publish with it, and what changes between two versions.
sidebar:
  order: 9
---

## Your key

A campus takes a package only from the publishers it accepts, by their key.

```bash
kampus plugin key publisher.key
```

It writes your **private key** in that file and says the **public** one.

- The private key signs. Whoever has it publishes as you, and a campus cannot tell. Keep it out of every repository, with a copy in a safe place such as a password manager. In a pipeline, give it as a secret.
- The public key is for everybody. Publish it where people already trust you, such as your website, and not only beside the packages.

If you lose it or somebody else gets it, make another one and tell the administrators: they remove the old one, accept the new one under the same name, and your plugins go on. That name can have several keys at once, so you can change it without haste.

## The package

```bash
kampus plugin pack local_suggestions --key publisher.key
```

It builds the plugin, checks it as a campus would, signs it and writes `<type>_<name>-<version>.kplugin`. Whoever receives one sees what it is with:

```bash
kampus plugin show local_suggestions-0.1.0.kplugin
```

A `.kplugin` is a zip with the manifest, the component, the texts, the icons and the signature, and nothing else. The signature covers every file, so nothing can be changed, added or taken out.

Without `--key` the package is not signed. A campus takes it only if whoever operates it accepted that, which is meant for a campus where plugins are being written.

## What to publish

Put the package where people can download it, such as the releases of your repository, with:

- What it does, with a picture.
- What it asks for and why, and what personal data it keeps.
- Which versions of the interfaces it needs.
- Your public key, or where it is.
- What changed in each version.
- How to report a problem, and a security hole [in private](/plugin-developers/quality/security/#if-somebody-finds-a-hole).

:::note[Status]
There is no catalogue of plugins. Each administrator gets the package from its publisher.
:::

Your plugin talks to Kampus only through its interfaces, but the kit it is built with, `kampus-sdk`, is part of Kampus and has its licence, the AGPL, version 3 or later. Choose `AGPL-3.0-or-later` unless you have a reason.

## A new version

1. Change `version` in the manifest. A campus never takes the same one again, or an older one.
2. If a table changes, add a step. Do not touch the ones that were published.
3. Run the tests, pack and publish.

| When a campus receives it | What happens |
| --- | --- |
| It asks for the same as before | An administrator reviews it and accepts, and it takes the place of the other |
| It asks for more | What is new is marked. The version of before goes on until somebody accepts |
| It is of another publisher | It is refused |
| A step of its tables fails | Everything stays as it was |

Your plugin can do something at that moment, in `upgraded`, with its tables ready:

```rust
fn upgraded(from: &str) -> Result<()> { … }
```

Keep it short. If it answers a problem, the version is not installed. For what takes long, leave a job.

### Do not break what people have

- Do not change the name of a permission, a setting, a page or an event: roles, values, menus and rules point to them.
- Do not change `id`, `type` or `name`. It would be another plugin.

## Which campuses run it

`sdk = "^1.0"` says that it works with version 1 of the interfaces, from 1.0 on. In a major version they only grow, so what you publish today runs on the campuses of tomorrow without building it again. If you use something that came in 1.2, write `^1.2`, and an older campus says why it does not take it.

## Next

- [Limits and failures](/plugin-developers/installable/limits/)
- [The guide of administrators](/administrators/plugins/), to see it from the other side
