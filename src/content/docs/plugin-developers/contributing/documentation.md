---
title: Contributing to this documentation
description: Correcting a page, adding a guide, translating, and the checks of the site.
sidebar:
  order: 2
---

This site is a repository, [kampus-docs](https://github.com/didactika/kampus-docs), made with [Starlight](https://starlight.astro.build). Correcting a mistake is the best way to start: if something confused you, it will confuse the next one.

## Running it

```bash
git clone https://github.com/didactika/kampus.git
git clone https://github.com/didactika/kampus-docs.git
cd kampus-docs
docker compose up -d
```

At `http://localhost:8096`, each page is loaded again when you save it. The two repositories go side by side, because part of the site is generated from the other.

## Where everything is

| Folder | Holds |
| --- | --- |
| `src/content/docs/<audience>/` | The pages in English |
| `src/content/docs/es/<audience>/` | The same in Spanish, with the same name of file |
| `src/content/docs/reference/` | **Generated.** Do not edit it: it is corrected in the code of Kampus |
| `samples/` | The plugins of the tutorials, complete |
| `tools/` | The generators and the checks |

## The code of the guides

A guide does not contain copies of the code of a tutorial. It shows the real file from `samples/`:

```mdx
import Sample from '../../../../components/Sample.astro';

<Sample file="crates/widget/plugins/motto/src/module.rs" />
<Sample file="crates/widget/plugins/bookmarks/src/privacy/mod.rs" from="/// The handlers of this plugin." />
```

The files of `samples/crates/` keep the paths of Kampus; those of `samples/installable/` are plugins on their own, where `kampus plugin test` works. To try a change, copy them over a checkout, register them, compile and test. What does not compile is not published. Short fragments in a page follow the same rule: they are taken from real code, or tried before.

## Writing

- Say first **what it is for**, then how it is done.
- Document what exists. If the design goes further, put it in a note called **Status**, in plain words.
- One idea for each sentence. Without "simply", "just" or "obviously".
- Examples with invented data: `example.org`, and people without a surname.
- Explain why, and warn of the mistakes you made.
- Finish with where to go next.

The guides for learners, teachers and administrators name things as they are on the screen, and have no code.

## Checks

```bash
docker compose exec site npm run headers
docker compose exec site npm run coverage
docker compose exec site npm run build
docker compose exec site npm run links
```

| Check | Looks at |
| --- | --- |
| `headers` | The header of each source file; `-- --fix --author "Your Name <you@example.org>"` writes it |
| `coverage` | That everything available in Kampus has a guide for each of its roles. A guide says what it covers in a comment that starts with `covers:` and lists the use cases |
| `build` | That the site is built |
| `links` | That each internal link, with its anchor, leads somewhere |

Add a line to `CHANGELOG.md`, and open a pull request against the release branch.

## Translating

The guides of learners, teachers and administrators are in English and Spanish, and a change goes in both. Those of developers are in English, but for the chapter of [installable plugins](/plugin-developers/installable/), which is in both. To add another language, open an issue: it needs somebody to keep it.
