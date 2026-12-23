---
title: Access and permissions
description: Declaring permissions, checking them in the right scope, filtering lists and giving roles.
sidebar:
  order: 1
---

Everything a person may do is a **permission**, and every check asks three things: who, which permission, and **where**. The answer comes from the roles the person holds there or above. You declare the permissions of your plugin and check them; Kampus does the rest, including the administration of roles.

## Scopes

A *scope* is a place. Scopes form a tree, and what holds in one holds below it:

```text
platform
└─ campus
   ├─ user                 one per person, for what is theirs
   └─ category             may hold other categories
      └─ course
         ├─ section        may hold other sections
         └─ activity
```

Records of the core carry their scope: `course.scope`, `section.scope`, `module.scope`. In a route, `caller.campus` is the scope of the campus.

## Declaring

```rust
use kampus_module::{PermissionDeclaration, PermissionKind, Risk, ScopeKind};

/// Set how the plugin works in a scope.
pub const CONFIGURE: &str = "widget_bookmarks.setting.manage";

pub const PERMISSIONS: &[PermissionDeclaration] = &[PermissionDeclaration {
    code: CONFIGURE,
    kind: PermissionKind::Write,
    risks: &[Risk::Configuration],
    lowest_kind: ScopeKind::Campus,
}];
```

| Field | How to choose it |
| --- | --- |
| `code` | `<component>.<entity>.<action>`. Name the action, not the role: `report.export`, never `report.teacher` |
| `kind` | `Read` or `Write`. Guests, frozen scopes and people viewing as another role never write |
| `risks` | What it can expose: `PersonalData`, `Configuration`, `ScriptInjection`, `DataLoss`, `TrustEscalation`, `Spam`. They warn whoever gives it, and changing a risky one in a scope asks for more |
| `lowest_kind` | The deepest scope where it means something. A permission over the campus is not offered in a course |

Its name for people goes in your texts, under `<code>.permission`:

```json
{ "widget_bookmarks.setting.manage.permission": "Configure bookmarks" }
```

### What the default roles get

`src/permissions/templates.rs` gives values to the role templates. The templates of all components are merged, so name only the roles that need something:

```rust
pub const TEMPLATES: &[RoleTemplateDeclaration] = &[RoleTemplateDeclaration {
    code: "authenticated_user",
    version: 1,
    values: &[(KEEP_OWN, Value::Allow)],
}];
```

The templates are `platform_administrator`, `campus_administrator`, `manager`, `course_creator`, `teacher`, `non_editing_teacher`, `section_leader`, `learner`, `mentor`, `authenticated_user` (everybody who signs in) and `guest`. Installing your plugin gives these values to the roles that exist. Afterwards each campus decides.

`Value` is `Allow`, `Deny` (not here, but a lower scope may) or `Forbid` (nobody can allow it below). A template rarely needs more than `Allow`.

## Checking

```rust
self.access.require(actor, CONFIGURE, campus).await?;
```

`require` ends with `permission_denied` when the actor may not. Put it at the start of the **service**, not in the route, so that jobs, commands and other callers cannot go around it.

| Method | Use |
| --- | --- |
| `require(actor, permission, scope)` | To go on only if they may |
| `check(actor, permission, scope)` | To know it: `.allowed` in the answer, together with the reason |
| `require_in(&mut tx, …)`, `check_in(&mut tx, …)` | Inside a transaction |
| `allowed_scopes(actor, permission)` | The scopes where they may, to filter a short list in its query |
| `granting_in(&mut conn, actor, permission, within, kinds)` | The same within a place and below it, for a large tree such as a catalogue |

### Lists

Never check row by row. A page of 50 courses would cost 50 checks, and the total and the paging would be wrong. Ask where the person may once, and let the query filter:

```rust
let scopes: Vec<uuid::Uuid> = self
    .access
    .allowed_scopes(actor, VIEW)
    .await?
    .iter()
    .map(|scope| scope.as_uuid())
    .collect();
// … where t.scope_id = any($1)
```

`allowed_scopes` returns every scope where the person may, those below their roles included, and decides each one apart. It suits people who hold a role in a few courses. For somebody with a role over a whole campus, or a list that starts from a place, use `granting_in`: it checks only where the answer can change, and `holds_along` tells it for a row from the chain of its scopes.

### In a route

```rust
let actor = caller.acting(shared.identity()?, KEEP_OWN, caller.campus).await?;
```

An API token carries only some permissions of its owner. `acting` checks that the token carries this one, and returns the actor for the service, which still checks the person.

## Hiding what may not be seen

When a person may not even know that something exists, answer `not_found` instead of `permission_denied`. For what belongs to one person, put the owner in the query: a record of someone else and one that does not exist then give the same answer.

## Giving roles

A module can give a role while something lasts, as enrolment does:

```rust
let grant = access
    .grant_for_module_in(&mut tx, NAME, role, course.scope, account, until)
    .await?;
```

The grant belongs to your component: only `revoke_for_module_in` with the same name removes it. Keep its identifier with your record, and remove it in the transaction that ends the reason.

## Common mistakes

| Mistake | Consequence |
| --- | --- |
| Checking in the campus what happens in a course | A teacher of one course is refused, or a manager of the campus may do what the course forbids |
| Checking only in the interface | The API is open to anyone with a session |
| Asking for a role instead of a permission | It stops working in the campus that renamed its roles |
| One permission for reading and changing | Nobody can be given only the first |

## See also

[Permissions of every module](/reference/permissions/) · [Roles, for administrators](/administrators/roles-and-permissions/) · [Security checklist](/plugin-developers/quality/security/)
