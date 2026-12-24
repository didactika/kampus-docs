<p align="center"><img src="src/assets/kampus-docs-logo.svg" alt="Kampus Docs" width="128"></p>

# Kampus Docs

The documentation of [Kampus](https://github.com/didactika/kampus) for every role: learners, teachers, administrators, operators, integrators, plugin developers and platform developers. It is versioned with Kampus: the `release/X.Y.Z` branch describes Kampus `X.Y.Z`, and `main` holds the released versions.

## Run it

Nothing but Git and Docker is needed. With the Kampus repository cloned next to this one:

```bash
docker compose up -d        # http://localhost:8096
docker compose logs -f site
docker compose down
```

Pages reload when you edit them; the server polls for changes (`KAMPUS_DOCS_POLL` and `CHOKIDAR_USEPOLLING`), so this also works with Docker on Windows. Every 30 seconds `tools/sync-spec.mjs` reads the Kampus repository (`KAMPUS_REPO_DIR`, by default `../kampus`) and refreshes the use cases each guide lists, with their status, and the changelog.

## Layout

| Path | Content |
| --- | --- |
| `src/content/docs/<audience>/` | The guides of each audience, in English |
| `src/content/docs/es/<audience>/` | The same guides in Spanish; a missing page falls back to English |
| `samples/` | The complete plugins of the tutorials, compiled and tested with Kampus: in `crates/`, at the paths they have in its repository; in `installable/`, as plugins on their own |
| `src/components/` | The site title, the use-case list and `Sample`, which shows a file of `samples/` in a page |
| `src/styles/kampus-docs.css` | The look of Didactika's documentation: palette, typography, components |
| `tools/sync-spec.mjs` | Synchronisation with the Kampus repository: use cases, changelog and the reference pages (`tools/reference-pages.mjs`, from the declarations, the description of the API and the design system of Kampus) |
| `src/content/docs/reference/` | Permissions, settings, features and terms, events, notifications, jobs, widgets and outlines, activities and rules, adapters, files and commands, the HTTP API, components and icons, generated; do not edit them |
| `src/assets/guides/` | The screenshots of the guides, one folder for each language |
| `tools/guide-screenshots.mjs` | Takes them again: it fills a course nobody uses of a development site with invented people, and takes everything away at the end. Its header says what it needs |
| `tools/check-coverage.mjs` | Every available use case is documented for its roles: a guide of each role declares it with `<!-- covers: name -->` |
| `tools/check-links.mjs` | Every internal link of the built site leads to a page and an anchor that exist |

## Contributing

Every source file starts with the Kampus file header (`node tools/check-headers.mjs --fix --author "Your Name <you@example.org>"` writes it); pages are Markdown or MDX with front matter. Each change adds its entry to `CHANGELOG.md`. CI (`.github/workflows/docs.yml`) checks the headers, the coverage of the use cases, the build and the links: `npm run headers`, `npm run coverage`, `npm run build`, `npm run links`.

## Licence

GNU Affero General Public License, version 3 or later. Copyright (c) 2026 Didactika. See [LICENSE](LICENSE).
