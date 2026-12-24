---
title: What you need
description: The development environment of a plugin, all in Docker, and the commands you will use every day.
sidebar:
  order: 2
---

**Git** and **Docker**. Rust, Node and PostgreSQL come in containers, at the versions Kampus uses, so your machine and the checks of the project never disagree.

## Get Kampus running

```bash
git clone https://github.com/didactika/kampus.git
cd kampus
git switch release/0.1.0
docker compose up -d --build server web
```

The first build takes several minutes; the next ones reuse it. When it ends:

| Address | What is there |
| --- | --- |
| `http://localhost:8101` | The web client. Sign in as `admin` with `kampus-development-password` |
| `http://localhost:8100/api/v1/openapi.json` | The description of the API of your build, your routes included |
| `http://localhost:58025` | Every mail Kampus sends, caught by a test mail server |
| `localhost:55432` | PostgreSQL (`kampus` / `kampus`) |

## Where a plugin lives while you write it

Inside your checkout of Kampus, in the folder of its type:

```text
crates/widget/plugins/<name>/      a widget
crates/outline/plugins/<name>/     an outline
crates/activity/plugins/<name>/    an activity
crates/local/plugins/<name>/       a local plugin
crates/<port>/adapters/<name>/     an adapter
```

Work on a branch of your own.

### A repository of your own

If the plugin has [its own repository](/plugin-developers/life/distributing/), clone it in that folder and work there:

```bash
git clone git@example.org:campus/kampus-widget-agenda.git crates/widget/plugins/agenda
docker compose -f tools/docs-check/compose.yaml run --rm repo --fix
```

The checks take it as a plugin of another repository: its `.git`, its `LICENSE` and its `CHANGELOG.md` are welcome, and its headers are your business. Commit and push from that folder; Kampus does not see it as its own.

To begin one, copy a plugin of the same type and change its names. The [samples](https://github.com/didactika/kampus-docs/tree/release/0.1.0/samples) of this guide are a good start.

## Everyday commands

Run them from the root of the checkout.

| To… | Run |
| --- | --- |
| Register a plugin after creating, renaming or removing its folder, and write its missing file headers | `docker compose -f tools/docs-check/compose.yaml run --rm repo --fix --author "Your Name <you@example.org>"` |
| Check the layout, the names and the imports | `docker compose -f tools/docs-check/compose.yaml run --rm repo` |
| Format the Rust code | `docker compose run --rm rust cargo fmt --all` |
| Lint the server half | `docker compose run --rm rust cargo clippy -p kampus-widget-motto --all-targets -- -D warnings` |
| Test the server half | `docker compose run --rm rust cargo test -p kampus-widget-motto` |
| Build and see it | `docker compose up -d --build server web` |

`docker compose run --rm rust` starts the services the tests use (PostgreSQL, a mail server, an S3 store…) the first time.

For the client half, use a container of Node with the checkout mounted. An alias keeps it short:

```bash
alias kampus-node='docker run --rm -it -v "$PWD:/repo" -w /repo node:24-slim'

kampus-node npm install                         # once, and each time a plugin is added
kampus-node npm run check -w @kampus/web        # the types, plugins included
kampus-node npm run build -w @kampus/web        # the whole client
```

On Windows, run them in Git Bash with `MSYS_NO_PATHCONV=1` in front, or in WSL.

## The development server of the client

`docker compose up --build web` builds the client as in production, which takes a minute. To see each change at once, run the client in development mode against the server of Compose:

```bash
docker run --rm -it --network kampus_default -p 3100:3000 \
  -v "$PWD:/repo" -w /repo -e KAMPUS_API_URL=http://server:8080 \
  node:24-slim npm run dev -w @kampus/web
```

Then open `http://localhost:3100`. The registries of plugins and texts are written when it starts, so restart it after adding a plugin or changing a file of `strings/`.

## Common problems

| What you see | Why |
| --- | --- |
| `the module registry is out of date` | A plugin folder was added or removed; run the repository check with `--fix` |
| The image of the server fails with `cannot update the lock file … because --locked was passed` | Images build with `--locked`. Run any `cargo` command in the toolbox first, such as `cargo test -p <your crate>`, which writes the plugin into `Cargo.lock`, and commit that file |
| `npm ci` fails with *package.json and package-lock.json are not in sync* | Run `npm install` once and commit `package-lock.json` |
| `the server does not compile with it` when adding a plugin | The plugin is for another release of Kampus, or is broken. Nothing was changed; the lines below say what the compiler found |
| `cargo` builds everything again each time | Two checkouts share one build volume. Give each its own Compose project name (`docker compose -p <name>`) |

## Next

[Your first plugin](/plugin-developers/start/first-plugin/).
