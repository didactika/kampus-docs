---
title: Commands
description: Giving the operator a command of the server for what does not belong in the interface.
sidebar:
  order: 21
---

A component can add commands to `kampus-server`, for whoever operates the installation: repairing something, importing at once what a job would do later, looking inside.

```rust
use kampus_module::{Argument, Command, CommandContext, CommandFuture};

/// The commands of this plugin.
pub const COMMANDS: &[Command] = &[Command {
    name: "count",
    summary: "Say how many bookmarks a person keeps",
    arguments: &[Argument { name: "account", summary: "The account", required: true }],
    run: count,
}];

/// Counts the links of an account.
fn count<'c>(context: &'c CommandContext, arguments: &'c [String]) -> CommandFuture<'c> {
    Box::pin(async move {
        let account: PrincipalId = arguments[0].parse()?;
        let kept = kept_by(&context.db, account).await?;
        Ok(vec![format!("{kept} bookmark(s)")])
    })
}
```

In the descriptor: `commands: crate::commands::COMMANDS`. Then:

```bash
kampus-server widget_bookmarks --help
kampus-server widget_bookmarks count 01a2a367-dd1a-7377-ae27-df6ad370aacd
```

- `context.db` is the database of the installation, and `context.secret_key` its key, for components that seal secrets. Build your service from them: a command runs without the server, so there is no `ServiceContext`.
- The number of arguments is already checked against the declaration, and a wrong one shows the usage.
- Return the lines to show. Do not print: the linter refuses `println!`.
- Names go in kebab case.

## Who runs it

Whoever can run a command is already the operator, so there is **no permission to check**. For the same reason, do not offer a command as a way around what the interface forbids. If it deletes or changes a lot, say what it will do and ask for an argument that confirms it.

Work that must happen regularly is not a command: it is a [scheduled job](/plugin-developers/apis/jobs/), which the operator can also run at once with `kampus-server tasks`.

## See also

[The commands of the server, for operators](/operators/)
