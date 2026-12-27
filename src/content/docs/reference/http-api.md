---
title: HTTP API
description: Every operation of the HTTP API of Kampus, by module, with what it takes and answers.
sidebar:
  order: 11
---

<!-- Generated from the declarations of Kampus 0.1.0; do not edit. -->

Every path is under `/api/v1`. A server gives the complete description, with every schema, at `/api/v1/openapi.json` (see [the API description](/integrators/api-description/)); the types named here are its schemas, and those of `@kampus/sdk`. How to call it is in [calling the API](/integrators/calling-the-api/), and how a plugin adds routes in [HTTP routes](/plugin-developers/apis/http/).

## `events`

Events with their outbox, listeners and the audit log.

| Operation | Takes | Answers |
| --- | --- | --- |
| `GET /events/deliveries`<br/>The deliveries of the installation in a state (query `state`, `dead` when not given), the newest event first, a page at a time (query `limit`, `after`) | — | 200 `PageOfDelivery` |
| `POST /events/deliveries/retry`<br/>Run every dead delivery again | — | 202 `Retried` |
| `POST /events/deliveries/{listener}/{event}/retry`<br/>Run the dead delivery of an event to a listener again | — | 202 `Retried` |
| `GET /events/scopes/{scope}/audit`<br/>What happened in a scope and below it, newest first, a page at a time (query `person` who did it or whom it is about, `actor`, `object`, `code`, `from`, `until`, `limit`, `after`) | — | 200 `PageOfAuditEntry` |
| `GET /events/scopes/{scope}/audited-types`<br/>The types of events the audit log keeps | — | 200 `AuditedType[]` |

## `tasks`

Durable job queue and schedules.

| Operation | Takes | Answers |
| --- | --- | --- |
| `GET /tasks/job-types`<br/>The types of jobs of the installation | — | 200 `JobType[]` |
| `GET /tasks/jobs`<br/>The background work of the installation, newest first, a page at a time (query `type`, `state`, `limit`, `after`) | — | 200 `PageOfJob` |
| `GET /tasks/jobs/{job}`<br/>A job with its attempts, oldest first | — | 200 `JobDetail` |
| `POST /tasks/jobs/{job}/cancel`<br/>Cancel a job: one that waits at once, and one that runs at its next step | — | 202 `Job` |
| `POST /tasks/jobs/{job}/retry`<br/>Do a failed job again | — | 202 `Job` |
| `GET /tasks/schedules`<br/>When what repeats is done, with its last and next time | — | 200 `Schedule[]` |
| `PATCH /tasks/schedules/{schedule}`<br/>Change when a job is done, or stop doing it; `If-Match` carries its version | `JSON` | 200 `Schedule` |
| `POST /tasks/schedules/{schedule}/run`<br/>Do the job of a schedule now | — | 202 `Job` |

## `access`

Scopes, principals, roles, grants, overrides and permission checks.

| Operation | Takes | Answers |
| --- | --- | --- |
| `DELETE /access/grants/{grant}`<br/>Take a grant back | — | 204 — |
| `GET /access/principals/{principal}/grants`<br/>The roles a principal holds in every scope, newest first | — | 200 `GrantView[]` |
| `DELETE /access/roles/{role}`<br/>Delete a role nobody holds that is not the one the campus has from its template (`If-Match` with its version) | — | 204 — |
| `GET /access/roles/{role}`<br/>A role with its values | — | 200 `RoleView` |
| `PATCH /access/roles/{role}`<br/>Change the name of a role, where it is granted, whom it may act on, its values or its second factor, all or nothing (`If-Match` with its version) | `JSON` | 200 `RoleView` |
| `PUT /access/roles/{role}/permissions/{permission}`<br/>Set the value a role gives a permission; null takes it away (`If-Match` with the version of the role) | `JSON` | 200 `RoleView` |
| `POST /access/roles/{role}/reset`<br/>Give a role back the values of the latest version of its template (`If-Match` with the version its differences were read of) | — | 200 `RoleView` |
| `PUT /access/roles/{role}/second-factor`<br/>Whether whoever holds a role must sign in with a second factor (`If-Match` with the version of the role) | `JSON` | 200 `RoleView` |
| `GET /access/roles/{role}/template-differences`<br/>What a role gives that the latest version of its template does not, and the other way round, with the version of the role in `ETag` | — | 200 `RoleDifference[]` |
| `GET /access/scopes/{scope}/abilities`<br/>What the caller may do in a scope: the permissions a check there would allow | — | 200 `PermissionInfo[]` |
| `GET /access/scopes/{scope}/explain`<br/>Why a principal may or may not use a permission in a scope (query `principal` and `permission`) | — | 200 `Decision` |
| `GET /access/scopes/{scope}/grants`<br/>The roles granted in a scope itself, newest first, a thousand at most (query `role`, `limit`, `after`) | — | 200 `GrantView[]` |
| `POST /access/scopes/{scope}/grants`<br/>Grant a role to a principal in a scope; whoever holds it there already keeps their grant, with the period this one says (200) | `JSON` | 201 `IdentifiedGrantId` |
| `GET /access/scopes/{scope}/overrides`<br/>The values a scope gives permissions for roles, in place of theirs | — | 200 `OverrideView[]` |
| `PUT /access/scopes/{scope}/overrides/{role}/{permission}`<br/>Override the value of a permission for a role in a scope and below; null takes the override away (`If-Match` with the version of the override, 0 when there is none) | `JSON` | 204 — |
| `GET /access/scopes/{scope}/path`<br/>A scope and the scopes above it, nearest first, with their kinds, for whoever is signed in | — | 200 `PathScope[]` |
| `GET /access/scopes/{scope}/permissions`<br/>Every declared permission, with what it can expose and the lowest scope where it means something | — | 200 `PermissionInfo[]` |
| `GET /access/scopes/{scope}/roles`<br/>The roles of the campus of a scope, with their values | — | 200 `RoleView[]` |
| `POST /access/scopes/{scope}/roles`<br/>Create a role in a campus from a template | `JSON` | 201 `RoleView` |
| `DELETE /access/scopes/{scope}/view-as`<br/>Stop seeing a scope as a role | — | 204 — |
| `GET /access/scopes/{scope}/view-as`<br/>The roles the caller may see a scope as; none for whoever may not | — | 200 `ViewAsRole[]` |
| `POST /access/scopes/{scope}/view-as`<br/>See a scope and everything below it as a role: the session of the browser only reads, and only what the role reads there, until it leaves, an hour goes by or it ends | `JSON` | 201 `ViewAs` |
| `GET /access/view-as`<br/>What the session of the browser sees as another role now; not found when it sees nothing so | — | 200 `ViewAs` |

## `settings`

Typed settings resolved through the scope tree.

| Operation | Takes | Answers |
| --- | --- | --- |
| `GET /settings/scopes/{scope}`<br/>The settings a scope may set and the caller may change, with their values, origins and locks (query `q`) | — | 200 `ScopeSetting[]` |
| `DELETE /settings/scopes/{scope}/{key}`<br/>Remove the value a scope sets, so it comes from above again | — | 200 `ScopeSetting` |
| `GET /settings/scopes/{scope}/{key}`<br/>A setting of a scope | — | 200 `ScopeSetting` |
| `PUT /settings/scopes/{scope}/{key}`<br/>Set a setting in a scope, and lock it for the scopes below; `If-Match` carries its version, 0 when the scope sets none | `JSON` | 200 `ScopeSetting` |
| `GET /settings/scopes/{scope}/{key}/history`<br/>The changes of a setting in a scope, newest first | — | 200 `SettingChange[]` |

## `identity`

Accounts, credentials, sign-in, second factors, sessions and API tokens.

| Operation | Takes | Answers |
| --- | --- | --- |
| `GET /identity/accounts/{id}`<br/>An account, with its version as ETag | — | 200 `Account` |
| `POST /identity/accounts/{id}/invitation`<br/>Send the invitation of an account again, with a new link | — | 202 — |
| `GET /identity/accounts/{id}/references`<br/>The identifiers systems give an account | — | 200 `ExternalReference[]` |
| `DELETE /identity/accounts/{id}/references/{system}`<br/>Remove the identifier a system gave an account | — | 204 — |
| `PUT /identity/accounts/{id}/references/{system}`<br/>Give an account the identifier a system uses for it | `JSON` | 200 `ExternalReference[]` |
| `DELETE /identity/accounts/{id}/second-factors`<br/>Take every second factor and recovery code of another person away; their sessions end | — | 204 — |
| `GET /identity/accounts/{id}/second-factors`<br/>The second factors of an account, oldest first | — | 200 `SecondFactor[]` |
| `DELETE /identity/accounts/{id}/sessions`<br/>Sign an account out everywhere | — | 200 `Ended` |
| `GET /identity/accounts/{id}/sessions`<br/>The open sessions of an account, newest first | — | 200 `SessionSummary[]` |
| `DELETE /identity/accounts/{id}/sessions/{session}`<br/>End one session of an account | — | 204 — |
| `GET /identity/accounts/{id}/tokens`<br/>The API tokens of an account, newest first | — | 200 `TokenSummary[]` |
| `POST /identity/accounts/{id}/tokens`<br/>Create an API token for an account; shown this once | `JSON` | 201 `NewToken` |
| `POST /identity/accounts/{id}/transitions`<br/>Suspend, reactivate or delete an account | `JSON` | 204 — |
| `POST /identity/auth/confirm`<br/>Confirm a sign-up with its link and the password chosen | `JSON` | 204 — |
| `POST /identity/auth/email/confirm`<br/>Confirm a new email with its link | `JSON` | 204 — |
| `POST /identity/auth/invitations/accept`<br/>Accept an invitation with its link and the password chosen | `JSON` | 204 — |
| `GET /identity/auth/oidc/{provider}/callback`<br/>Finish a sign-in with what the provider sent back | — | 200 `SignInAnswer` |
| `GET /identity/auth/oidc/{provider}/start`<br/>Send the browser to the provider to sign in | — | 303 — |
| `GET /identity/auth/options`<br/>How people come into the campus: whether they may sign up, and the providers they sign in through | — | 200 `SignInOptions` |
| `POST /identity/auth/recovery`<br/>Send a recovery link; the answer is the same whether the email has an account | `JSON` | 202 — |
| `POST /identity/auth/recovery/complete`<br/>Complete a recovery with a new password | `JSON` | 204 — |
| `POST /identity/auth/recovery/needs`<br/>What completing a recovery needs besides its link | `JSON` | 200 `RecoveryNeeds` |
| `POST /identity/auth/second-factor`<br/>Complete a sign-in with a second factor | `JSON` | 200 `SignInAnswer` |
| `POST /identity/auth/second-factor/email-code`<br/>Send a code by email for a pending sign-in | `JSON` | 202 — |
| `POST /identity/auth/second-factor/setup`<br/>A new secret for the first authenticator app of a pending sign-in that needs one, confirmed with the proof `enrol_totp` | `JSON` | 200 `TotpSetup` |
| `POST /identity/auth/sign-in`<br/>Sign in with a credential; a second factor may follow | `JSON` | 200 `SignInAnswer` |
| `POST /identity/auth/sign-out`<br/>Close the session of the cookie | — | 204 — |
| `POST /identity/auth/sign-up`<br/>Sign up with an email; the answer is the same whether it has an account | `JSON` | 202 — |
| `POST /identity/auth/step-up`<br/>Prove the password again to raise the session for sensitive changes | `JSON` | 200 `SteppedUp` |
| `GET /identity/campuses/{campus}/accounts`<br/>The accounts of a campus, newest first, a page at a time (query `q`, `status`, `kind`, `ids`, `limit`, `after`); deleted ones only with `status=deleted` | — | 200 `PageOfAccount` |
| `POST /identity/campuses/{campus}/accounts`<br/>Invite a person to a campus, or create them active with a password chosen for them | `JSON` | 201 `IdentifiedPrincipalId` |
| `GET /identity/campuses/{campus}/accounts/by-reference/{system}/{external_id}`<br/>The account a system knows by an identifier in a campus | — | 200 `Account` |
| `POST /identity/campuses/{campus}/accounts/transitions`<br/>Suspend, reactivate or delete several accounts of a campus, each on its own | `JSON` | 200 `Outcome[]` |
| `GET /identity/campuses/{campus}/identity-providers`<br/>The identity providers of a campus | — | 200 `Provider[]` |
| `POST /identity/campuses/{campus}/identity-providers`<br/>Add an identity provider to a campus | `JSON` | 201 `IdentifiedProviderId` |
| `POST /identity/campuses/{campus}/service-accounts`<br/>Create a service account for an integration | `JSON` | 201 `IdentifiedPrincipalId` |
| `GET /identity/me`<br/>The account of the caller, with its version as ETag | — | 200 `Account` |
| `POST /identity/me/email`<br/>Change the email; a link to the new one confirms it | `JSON` | 202 — |
| `GET /identity/me/identity-links`<br/>The identities of providers linked to the account | — | 200 `IdentityLink[]` |
| `POST /identity/me/identity-links`<br/>Link an identity a provider vouched for to the account | `JSON` | 204 — |
| `DELETE /identity/me/identity-links/{id}`<br/>Take an identity of a provider away from the account | — | 204 — |
| `POST /identity/me/password`<br/>Change the password, proving the current one | `JSON` | 204 — |
| `POST /identity/me/recovery-codes`<br/>A new set of recovery codes, replacing the old ones | — | 201 `RecoveryCodes` |
| `GET /identity/me/second-factors`<br/>The second factors of the caller | — | 200 `SecondFactor[]` |
| `POST /identity/me/second-factors/email`<br/>Add codes by email as a second factor | `JSON` | 201 `Added` |
| `POST /identity/me/second-factors/totp`<br/>A new secret for an authenticator app, to confirm | — | 200 `TotpSetup` |
| `POST /identity/me/second-factors/totp/confirm`<br/>Add an authenticator app with a code it shows | `JSON` | 201 `Added` |
| `DELETE /identity/me/second-factors/{id}`<br/>Remove a second factor | — | 204 — |
| `GET /identity/me/sessions`<br/>The open sessions of the caller | — | 200 `SessionSummary[]` |
| `DELETE /identity/me/sessions/{id}`<br/>Close a session of the caller | — | 204 — |
| `GET /identity/me/tokens`<br/>The API tokens of the caller | — | 200 `TokenSummary[]` |
| `POST /identity/me/tokens`<br/>Create an API token; shown this once | `JSON` | 201 `NewToken` |
| `DELETE /identity/me/tokens/{id}`<br/>Revoke an API token of the caller | — | 204 — |
| `DELETE /identity/tokens/{id}`<br/>Revoke an API token of any account | — | 204 — |

## `files`

Uploads, de-duplicated storage and permission-checked serving of files.

| Operation | Takes | Answers |
| --- | --- | --- |
| `GET /files/content/{id}`<br/>The content behind a signed link; with Range, 206 and the part asked for | — | 200 `application/octet-stream` |
| `GET /files/files/{id}`<br/>A file the caller may read | — | 200 `File` |
| `GET /files/files/{id}/conversions/{kind}`<br/>A conversion of a file, such as its thumbnail; 202 while it is queued | — | 200 `Conversion` |
| `POST /files/files/{id}/url`<br/>A signed link that reads the file for a few minutes; with `download=true`, one that always saves it | — | 200 `SignedUrl` |
| `POST /files/links`<br/>Signed links to several files at once, such as those of a text; those the caller may not read are left out | `JSON` | 200 `LinkedFile[]` |
| `GET /files/people/{id}/quota`<br/>How much the files of a person may take, and take | — | 200 `Quota` |
| `PUT /files/people/{id}/quota`<br/>Set the limit of a person; no limit with null | `JSON` | 200 `Quota` |
| `GET /files/scopes/{scope}/quota`<br/>How much the files of a scope may take, and take | — | 200 `Quota` |
| `PUT /files/scopes/{scope}/quota`<br/>Set the limit of a scope; no limit with null | `JSON` | 200 `Quota` |
| `POST /files/uploads`<br/>Open an upload into an area of a scope | `JSON` | 201 `Upload` |
| `GET /files/uploads/{id}`<br/>An upload of the caller, with how much of its content arrived | — | 200 `Upload` |
| `POST /files/uploads/{id}`<br/>Complete an upload into a file | — | 201 `File` |
| `PUT /files/uploads/{id}`<br/>Send the content of an open upload, or with Content-Range the part that goes on where the upload is | `application/octet-stream` | 200 `Upload` |

## `customise`

Terminology, feature flags, custom fields, layouts, menus and themes resolved through the scope tree.

| Operation | Takes | Answers |
| --- | --- | --- |
| `GET /customise/field-kinds`<br/>The kinds of entity custom fields can be added to in this build | — | 200 `FieldKindInfo[]` |
| `DELETE /customise/fields/{id}`<br/>Delete a custom field with its values | — | 204 — |
| `GET /customise/fields/{id}`<br/>A custom field | — | 200 `Field` |
| `GET /customise/imports/{id}`<br/>An import with its differences | — | 200 `Import` |
| `POST /customise/imports/{id}/apply`<br/>Apply a previewed import | — | 200 `Import` |
| `GET /customise/languages`<br/>The languages installed on the site, and the one and the time zone the campus of the request has by default | — | 200 `Languages` |
| `GET /customise/lists`<br/>The sizes of page lists of the campus of the request offer when they set none of their own | — | 200 `Lists` |
| `GET /customise/rule-vocabulary`<br/>The events that trigger rules and the actions rules take in this build | — | 200 `RuleVocabulary` |
| `DELETE /customise/rules/{id}`<br/>Delete a rule | — | 204 — |
| `GET /customise/rules/{id}`<br/>A rule, with its version as ETag | — | 200 `Rule` |
| `PUT /customise/rules/{id}`<br/>Replace a rule | `JSON` | 200 `Rule` |
| `GET /customise/rules/{id}/runs`<br/>The last runs of a rule | — | 200 `RuleRun[]` |
| `GET /customise/scopes/{scope}/brand`<br/>The name, the logo and the mark that apply in a scope, with links to read them | — | 200 `Brand` |
| `PUT /customise/scopes/{scope}/brand/{kind}`<br/>Set the logo or the mark of a scope from an uploaded file, or take it away with null | `JSON` | 204 — |
| `GET /customise/scopes/{scope}/fields`<br/>The custom fields of a kind of entity in a scope (query `kind`) | — | 200 `Field[]` |
| `POST /customise/scopes/{scope}/fields`<br/>Create a custom field in a scope | `JSON` | 201 `Field` |
| `GET /customise/scopes/{scope}/flags`<br/>The features of a scope, on or off | — | 200 `Flag[]` |
| `DELETE /customise/scopes/{scope}/flags/{code}`<br/>Take back the value a scope gave a feature, so it is the one above gives | — | 200 `Flag` |
| `GET /customise/scopes/{scope}/flags/{code}`<br/>A feature of a scope | — | 200 `Flag` |
| `PUT /customise/scopes/{scope}/flags/{code}`<br/>Turn a feature of a scope on or off, and lock it | `JSON` | 200 `Flag` |
| `POST /customise/scopes/{scope}/imports`<br/>Preview the import of a package into a scope | `JSON` | 201 `Import` |
| `DELETE /customise/scopes/{scope}/layouts/{page_kind}`<br/>Go back to the layout the scope inherits | — | 200 `Layout` |
| `GET /customise/scopes/{scope}/layouts/{page_kind}`<br/>The layout of a kind of page in a scope, or previewed as a person (query `for`) | — | 200 `Layout` |
| `PUT /customise/scopes/{scope}/layouts/{page_kind}`<br/>Place widgets on the grid of a kind of page | `JSON` | 200 `Layout` |
| `DELETE /customise/scopes/{scope}/menus/{kind}`<br/>Go back to the menu the scope inherits | — | 200 `Menu` |
| `GET /customise/scopes/{scope}/menus/{kind}`<br/>A navigation menu of a scope | — | 200 `Menu` |
| `PUT /customise/scopes/{scope}/menus/{kind}`<br/>Replace the items of a navigation menu | `JSON` | 200 `Menu` |
| `POST /customise/scopes/{scope}/packages`<br/>Export the customisation of a scope as a package | `JSON` | 200 `Exported` |
| `GET /customise/scopes/{scope}/rules`<br/>The rules of a scope | — | 200 `Rule[]` |
| `POST /customise/scopes/{scope}/rules`<br/>Create a rule in a scope | `JSON` | 201 `Rule` |
| `GET /customise/scopes/{scope}/templates`<br/>The page templates of a page kind a scope gives (query `page_kind`), then those of the scopes above it | — | 200 `Listed` |
| `POST /customise/scopes/{scope}/templates`<br/>Create a page template in a scope | `JSON` | 201 `Template` |
| `PUT /customise/scopes/{scope}/templates/order`<br/>Put the page templates of a page kind of a scope in a new order | `JSON` | 200 `Listed` |
| `GET /customise/scopes/{scope}/terms`<br/>Every term of a scope in a language (query `language`), with where each word comes from | — | 200 `Term[]` |
| `DELETE /customise/scopes/{scope}/terms/{code}`<br/>Take back the name a scope gave a term (query `language`) | — | 200 `Term` |
| `GET /customise/scopes/{scope}/terms/{code}`<br/>A term of a scope in a language (query `language`) | — | 200 `Term` |
| `PUT /customise/scopes/{scope}/terms/{code}`<br/>Rename a term in a scope | `JSON` | 200 `Term` |
| `DELETE /customise/scopes/{scope}/theme`<br/>Go back to the theme the scope inherits | — | 200 `Theme` |
| `GET /customise/scopes/{scope}/theme`<br/>The theme of a scope | — | 200 `Theme` |
| `PUT /customise/scopes/{scope}/theme`<br/>Set the tokens of the theme of a scope | `JSON` | 200 `Theme` |
| `GET /customise/scopes/{scope}/theme.css`<br/>The theme of a scope as CSS custom properties | — | 200 `text/css` |
| `DELETE /customise/templates/{id}`<br/>Delete a page template with its arrangement and its audiences | — | 204 — |
| `GET /customise/templates/{id}`<br/>A page template with its audiences | — | 200 `Template` |
| `PUT /customise/templates/{id}`<br/>Rename a page template | `JSON` | 200 `Template` |
| `POST /customise/templates/{id}/apply`<br/>Discard in the background the own arrangements of the pages a page template reaches | — | 202 `AppliedTemplate` |
| `PUT /customise/templates/{id}/audiences`<br/>Replace whom or what a page template reaches | `JSON` | 200 `Template` |
| `GET /customise/templates/{id}/layout`<br/>The arrangement of a page template | — | 200 `Layout` |
| `PUT /customise/templates/{id}/layout`<br/>Place widgets on the grid of a page template | `JSON` | 200 `Layout` |
| `GET /customise/templates/{id}/reach`<br/>How many people or pages a page template reaches, and how many have their own arrangement | — | 200 `Reach` |

## `users`

Profiles, preferences and system groups.

| Operation | Takes | Answers |
| --- | --- | --- |
| `DELETE /users/accounts/{id}/picture`<br/>Take away the picture of an account | — | 204 — |
| `GET /users/accounts/{id}/picture`<br/>The file of the picture of an account | — | 200 `PictureFile` |
| `GET /users/accounts/{id}/profile`<br/>The profile of an account, with its version as ETag | — | 200 `Profile` |
| `PUT /users/accounts/{id}/profile`<br/>Replace the profile of an account | `JSON` | 200 `Profile` |
| `GET /users/campuses/{campus}/accounts`<br/>The accounts of a campus with the names they show, newest first, a page at a time (query `q`, `status`, `kind`, `ids`, `limit`, `after`); deleted ones only with `status=deleted` | — | 200 `PageOfNamedAccount` |
| `GET /users/campuses/{campus}/system-groups/by-reference/{system}/{external_id}`<br/>The group a system knows by an identifier in a campus | — | 200 `SystemGroup` |
| `DELETE /users/me/picture`<br/>Remove the picture of the caller | — | 204 — |
| `PUT /users/me/picture`<br/>Set the picture of the caller from an uploaded file | `JSON` | 204 — |
| `GET /users/me/preferences`<br/>The preferences of the caller, with their defaults | — | 200 `JSON` |
| `PATCH /users/me/preferences`<br/>Set some preferences of the caller; null clears one | `JSON` | 204 — |
| `GET /users/me/profile`<br/>The profile of the caller, with its version as ETag | — | 200 `Profile` |
| `PUT /users/me/profile`<br/>Replace the profile of the caller | `JSON` | 200 `Profile` |
| `GET /users/scopes/{scope}/roles/{role}/members`<br/>The people who hold a role in a scope, with their names, the last to receive it first, a page at a time (query `limit`, `after`) | — | 200 `PageOfRoleMember` |
| `GET /users/scopes/{scope}/system-groups`<br/>The system groups of a scope, by name, with how many people each holds | — | 200 `GroupSummary[]` |
| `POST /users/scopes/{scope}/system-groups`<br/>Create a system group in a scope | `JSON` | 201 `IdentifiedGroupId` |
| `PUT /users/scopes/{scope}/system-groups/by-reference/{system}/{external_id}`<br/>The group a system knows by an identifier; 201 when it was created in the scope | `JSON` | 200 `IdentifiedGroupId` |
| `DELETE /users/system-groups/{id}`<br/>Delete a system group with its memberships | — | 204 — |
| `GET /users/system-groups/{id}`<br/>A system group | — | 200 `SystemGroup` |
| `POST /users/system-groups/{id}/apply-rule`<br/>Apply the rule of a group to its members now | — | 200 `AppliedGroupRule` |
| `GET /users/system-groups/{id}/members`<br/>The members of a system group | — | 200 `SystemGroupMember[]` |
| `DELETE /users/system-groups/{id}/members/{account}`<br/>Remove a member | — | 204 — |
| `PUT /users/system-groups/{id}/members/{account}`<br/>Add a member by hand | — | 204 — |
| `GET /users/system-groups/{id}/references`<br/>The identifiers systems give a group | — | 200 `ExternalReference[]` |
| `DELETE /users/system-groups/{id}/references/{system}`<br/>Remove the identifier a system gave a group | — | 204 — |
| `PUT /users/system-groups/{id}/references/{system}`<br/>Give a group the identifier a system uses for it | `JSON` | 200 `ExternalReference[]` |

## `courses`

Categories, courses, sections, groups and group sets.

| Operation | Takes | Answers |
| --- | --- | --- |
| `GET /courses/campuses/{campus}/catalogue`<br/>A page of the courses of a campus the caller sees, with facets counted over those that match: query `q` (every word, ignoring case and accents), `category` (with its subcategories), `state`, `language` and `field.<code>` (each repeated: any value of one, all of them), `sort` (an order the catalogue offers), `page` (from 1), `size` (a size offered, or 0 for every course up to 500), `search` (a saved search to start from) and `locale` (the reader's language) | — | 200 `Catalogue` |
| `DELETE /courses/campuses/{campus}/catalogue/config`<br/>Remove the lists the campus sets, which then takes those of the scopes above | — | 200 `CatalogueConfig` |
| `GET /courses/campuses/{campus}/catalogue/config`<br/>The facets, fields of a card and orders of the catalogue of a campus, with where each list comes from | — | 200 `CatalogueConfig` |
| `PUT /courses/campuses/{campus}/catalogue/config`<br/>Replace the lists the campus sets for its catalogue; a list left empty is the one of the scopes above | `JSON` | 200 `CatalogueConfig` |
| `GET /courses/campuses/{campus}/categories`<br/>Categories under a parent (query `parent`, the top when absent), as the caller sees them | — | 200 `Category[]` |
| `POST /courses/campuses/{campus}/categories`<br/>Create a category under a parent and at a place | `JSON` | 201 `Category` |
| `PUT /courses/campuses/{campus}/categories/by-reference/{system}/{external_id}`<br/>Update the category a system knows by an identifier; 201 when it was created last under its parent | `JSON` | 200 `Category` |
| `GET /courses/campuses/{campus}/my-courses`<br/>A page of the courses of a campus the caller takes part in, with how many each view holds: query `q` (every word, ignoring case and accents), `view` (`all`, `in_progress`, `future`, `past`, `starred` or `put_away`; one put away is only in the last), `sort` (`name` or `newest`), `locale` (the reader's language), `limit` and `after` | — | 200 `MyCourses` |
| `GET /courses/campuses/{campus}/saved-searches`<br/>The saved searches of the catalogue of a campus, in their order | — | 200 `SavedSearch[]` |
| `POST /courses/campuses/{campus}/saved-searches`<br/>Add a saved search to the catalogue of a campus, after its others | `JSON` | 201 `SavedSearch` |
| `PUT /courses/campuses/{campus}/saved-searches/order`<br/>Put the saved searches of a campus in a new order, naming each once | `JSON` | 200 `SavedSearch[]` |
| `GET /courses/campuses/{campus}/{kind}/by-reference/{system}/{external_id}`<br/>The record of a kind a system knows by an identifier in a campus | — | 200 `Found` |
| `PUT /courses/categories/{category}/courses/by-reference/{system}/{external_id}`<br/>Update the course a system knows by an identifier; 201 when it was created last in the category | `JSON` | 200 `Course` |
| `DELETE /courses/categories/{id}`<br/>Delete an empty category | — | 204 — |
| `GET /courses/categories/{id}`<br/>A category the caller sees, with its version as ETag | — | 200 `Category` |
| `PUT /courses/categories/{id}`<br/>Replace the name, code, description and visibility of a category | `JSON` | 200 `Category` |
| `GET /courses/categories/{id}/catalogue`<br/>A page of the courses of a category and its subcategories, with the query of the catalogue of a campus | — | 200 `Catalogue` |
| `DELETE /courses/categories/{id}/catalogue/config`<br/>Remove the lists the category sets, which then takes those of the scopes above | — | 200 `CatalogueConfig` |
| `GET /courses/categories/{id}/catalogue/config`<br/>The facets, fields of a card and orders of the catalogue of a category, with where each list comes from | — | 200 `CatalogueConfig` |
| `PUT /courses/categories/{id}/catalogue/config`<br/>Replace the lists the category sets for its catalogue; a list left empty is the one of the scopes above | `JSON` | 200 `CatalogueConfig` |
| `GET /courses/categories/{id}/courses`<br/>Courses of a category the caller sees, in their order, a page at a time | — | 200 `PageOfCourse` |
| `POST /courses/categories/{id}/courses`<br/>Create a course as a draft, with its first section | `JSON` | 201 `Course` |
| `POST /courses/categories/{id}/move`<br/>Move a category under another parent and/or between two siblings | `JSON` | 200 `Category` |
| `GET /courses/categories/{id}/saved-searches`<br/>The saved searches of the catalogue of a category, those of the scopes above first | — | 200 `SavedSearch[]` |
| `POST /courses/categories/{id}/saved-searches`<br/>Add a saved search to the catalogue of a category, after its others | `JSON` | 201 `SavedSearch` |
| `PUT /courses/categories/{id}/saved-searches/order`<br/>Put the saved searches of a category in a new order, naming each once | `JSON` | 200 `SavedSearch[]` |
| `GET /courses/courses/{id}`<br/>A course with its owners, with its version as ETag | — | 200 `WithOwners` |
| `PUT /courses/courses/{id}`<br/>Replace the names, code, summary, layout, dates and visibility of a course | `JSON` | 200 `Course` |
| `GET /courses/courses/{id}/fields`<br/>The custom fields that apply to a course, with the values the caller sees | — | 200 `FieldEntry[]` |
| `PUT /courses/courses/{id}/fields/{code}`<br/>Set the value of a custom field of a course, or clear it with null | `JSON` | 200 `FieldEntry` |
| `GET /courses/courses/{id}/group-sets`<br/>The group sets of a course with their groups | — | 200 `GroupSet[]` |
| `POST /courses/courses/{id}/group-sets`<br/>Create a group set | `JSON` | 201 `GroupSet` |
| `GET /courses/courses/{id}/groups`<br/>The groups of a course the caller may see | — | 200 `Group[]` |
| `POST /courses/courses/{id}/groups`<br/>Create a group, optionally limited to a section | `JSON` | 201 `Group` |
| `POST /courses/courses/{id}/move`<br/>Move a course to another category and/or another place | `JSON` | 200 `Course` |
| `PUT /courses/courses/{id}/my-mark`<br/>Star a course the caller takes part in, or put it away in their own lists; nobody else sees it | `JSON` | 200 `CourseMark` |
| `GET /courses/courses/{id}/sections`<br/>The sections of a course the caller sees, depth first | — | 200 `Section[]` |
| `POST /courses/courses/{id}/sections`<br/>Add a section under a parent and at a place among its siblings | `JSON` | 201 `Section` |
| `PUT /courses/courses/{id}/state`<br/>Publish, take back to draft, archive, unarchive or schedule deletion | `JSON` | 200 `Course` |
| `DELETE /courses/group-sets/{id}`<br/>Delete a group set; its groups stay | — | 204 — |
| `PUT /courses/group-sets/{id}`<br/>Give a group set another name and code | `JSON` | 200 `GroupSet` |
| `DELETE /courses/group-sets/{id}/groups/{group}`<br/>Take a group out of a set | — | 204 — |
| `PUT /courses/group-sets/{id}/groups/{group}`<br/>Put a group of the same course in a set | — | 204 — |
| `DELETE /courses/groups/{id}`<br/>Delete a group | — | 204 — |
| `GET /courses/groups/{id}`<br/>A group the caller sees, with its version as ETag | — | 200 `Group` |
| `PUT /courses/groups/{id}`<br/>Replace a group | `JSON` | 200 `Group` |
| `GET /courses/groups/{id}/members`<br/>The members of a group with their names and their origin; deleted accounts are left out | — | 200 `NamedMember[]` |
| `POST /courses/groups/{id}/members`<br/>Add a participant to a group by hand | `JSON` | 204 — |
| `DELETE /courses/groups/{id}/members/{account}`<br/>Remove a manual membership | — | 204 — |
| `DELETE /courses/saved-searches/{id}`<br/>Delete a saved search | — | 204 — |
| `GET /courses/saved-searches/{id}`<br/>A saved search, with its version as ETag | — | 200 `SavedSearch` |
| `PUT /courses/saved-searches/{id}`<br/>Replace a saved search | `JSON` | 200 `SavedSearch` |
| `GET /courses/scopes/{scope}`<br/>The course or the category of a scope, by its name, for whoever sees it or looks at it as another role | — | 200 `NamedPlace` |
| `DELETE /courses/sections/{id}`<br/>Delete a section with the sections in it, recoverably | — | 204 — |
| `GET /courses/sections/{id}`<br/>A section the caller sees, with its version as ETag | — | 200 `Section` |
| `PUT /courses/sections/{id}`<br/>Replace the title, summary and visibility of a section | `JSON` | 200 `Section` |
| `POST /courses/sections/{id}/move`<br/>Move a section with its subtree under another parent and/or place | `JSON` | 200 `Section` |
| `POST /courses/sections/{id}/restore`<br/>Restore a deleted section with the sections deleted with it | — | 200 `Section` |
| `GET /courses/whereabouts`<br/>The course or the category each of some scopes is in, of those the caller sees (query `scopes`, separated by commas, at most 200) | — | 200 `Whereabouts[]` |
| `GET /courses/{kind}/{id}/references`<br/>The identifiers systems give a record (kind: categories, courses, sections, groups, group-sets) | — | 200 `ExternalReference[]` |
| `DELETE /courses/{kind}/{id}/references/{system}`<br/>Remove the identifier a system gave a record | — | 204 — |
| `PUT /courses/{kind}/{id}/references/{system}`<br/>Give a record the identifier a system uses for it | `JSON` | 200 `ExternalReference[]` |

## `enrol`

Method instances, enrolments and requests to join.

| Operation | Takes | Answers |
| --- | --- | --- |
| `GET /enrol/campuses/{campus}/enrolments/by-reference/{system}/{external_id}`<br/>The enrolment a system knows by an identifier in a campus | — | 200 `Enrolment` |
| `GET /enrol/courses/{id}/door`<br/>What the caller finds at the door of a course: whether they are in, what they must do first and the ways in they may take | — | 200 `Door` |
| `GET /enrol/courses/{id}/enrolment-instances`<br/>The enrolment instances of a course, each with how many people are enrolled through it | — | 200 `CountedInstance[]` |
| `POST /enrol/courses/{id}/enrolment-instances`<br/>Add an enrolment instance to a course | `JSON` | 201 `Instance` |
| `GET /enrol/courses/{id}/enrolment-requests`<br/>The pending enrolment requests of a course | — | 200 `NamedRequest[]` |
| `GET /enrol/courses/{id}/participants`<br/>The enrolments of a course in the order they were made (query `active`, `limit` up to 500, `after`); the `Link` header leads to the next ones | — | 200 `Participant[]` |
| `GET /enrol/courses/{id}/people`<br/>A page of the enrolments of a course by name (query `search`, `active`, `limit`, `after`) | — | 200 `People` |
| `DELETE /enrol/enrolment-instances/{id}`<br/>Delete an enrolment instance with its enrolments | — | 204 — |
| `GET /enrol/enrolment-instances/{id}`<br/>An enrolment instance, with its version as ETag | — | 200 `Instance` |
| `PUT /enrol/enrolment-instances/{id}`<br/>Replace the settings of an enrolment instance | `JSON` | 200 `Instance` |
| `POST /enrol/enrolment-instances/{id}/enrolments`<br/>Enrol people by hand, with an answer per person | `JSON` | 200 `Enrolled[]` |
| `PUT /enrol/enrolment-instances/{id}/enrolments/by-reference/{system}/{external_id}`<br/>Update the enrolment a system knows by an identifier; 201 when it was created in the instance | `JSON` | 200 `Enrolment` |
| `PUT /enrol/enrolment-instances/{id}/keys`<br/>Set or clear the enrolment key of a self instance | `JSON` | 204 — |
| `POST /enrol/enrolment-instances/{id}/self`<br/>Enrol the caller; 202 when it becomes a request | `JSON` | 201 `Joined` |
| `POST /enrol/enrolment-instances/{id}/sync`<br/>Synchronise an instance with its source now | — | 200 `Synced` |
| `DELETE /enrol/enrolment-requests/{id}`<br/>Withdraw the caller's own enrolment request | — | 204 — |
| `PUT /enrol/enrolment-requests/{id}/decision`<br/>Approve or reject an enrolment request | `JSON` | 200 `Request` |
| `DELETE /enrol/enrolments/{id}`<br/>Remove an enrolment | — | 204 — |
| `GET /enrol/enrolments/{id}`<br/>An enrolment, with its version as ETag | — | 200 `Enrolment` |
| `PUT /enrol/enrolments/{id}`<br/>Change the period or status of an enrolment | `JSON` | 200 `Enrolment` |
| `GET /enrol/enrolments/{id}/references`<br/>The identifiers systems give an enrolment | — | 200 `ExternalReference[]` |
| `DELETE /enrol/enrolments/{id}/references/{system}`<br/>Remove the identifier a system gave an enrolment | — | 204 — |
| `PUT /enrol/enrolments/{id}/references/{system}`<br/>Give an enrolment the identifier a system uses for it | `JSON` | 200 `ExternalReference[]` |
| `GET /enrol/me/requests`<br/>The requests of the caller that wait for a decision | — | 200 `OwnRequest[]` |

## `activities`

Course modules: activities and materials placed in the sections of a course.

| Operation | Takes | Answers |
| --- | --- | --- |
| `GET /activities/campuses/{campus}/course-modules/by-reference/{system}/{external_id}`<br/>The course module a system knows by an identifier in a campus | — | 200 `Module` |
| `DELETE /activities/course-modules/{id}`<br/>Put a course module in the recycle bin (query `remove_conditions` takes away the conditions that depend on it) | — | 204 — |
| `GET /activities/course-modules/{id}`<br/>A course module available to the caller, with its version as ETag | — | 200 `Module` |
| `PUT /activities/course-modules/{id}`<br/>Replace a course module | `JSON` | 200 `Module` |
| `DELETE /activities/course-modules/{id}/bin`<br/>Remove for good a course module waiting in the recycle bin | — | 204 — |
| `GET /activities/course-modules/{id}/conditions`<br/>The access conditions of a course module | — | 200 `JSON` |
| `PUT /activities/course-modules/{id}/conditions`<br/>Replace the access conditions of a course module; null removes them | `JSON` | 200 `JSON` |
| `POST /activities/course-modules/{id}/copy`<br/>Copy a course module to a section | `JSON` | 201 `Module` |
| `GET /activities/course-modules/{id}/effective-values/{account}`<br/>The settings of a course module as they apply to a person | — | 200 `Values` |
| `GET /activities/course-modules/{id}/exceptions`<br/>The exceptions of a course module | — | 200 `Exception[]` |
| `PUT /activities/course-modules/{id}/exceptions/accounts/{account}`<br/>Give a person an exception to the settings of a course module | `JSON` | 200 `Exception` |
| `PUT /activities/course-modules/{id}/exceptions/groups/{group}`<br/>Give a group an exception to the settings of a course module | `JSON` | 200 `Exception` |
| `GET /activities/course-modules/{id}/file`<br/>The file of a material | — | 200 `MaterialFile` |
| `PUT /activities/course-modules/{id}/file`<br/>Make an uploaded file the file of a material | `JSON` | 200 `MaterialFile` |
| `POST /activities/course-modules/{id}/move`<br/>Move a course module to another section and/or place | `JSON` | 200 `Module` |
| `GET /activities/course-modules/{id}/references`<br/>The identifiers systems give a course module | — | 200 `ExternalReference[]` |
| `DELETE /activities/course-modules/{id}/references/{system}`<br/>Remove the identifier a system gave a course module | — | 204 — |
| `PUT /activities/course-modules/{id}/references/{system}`<br/>Give a course module the identifier a system uses for it | `JSON` | 200 `ExternalReference[]` |
| `GET /activities/course-modules/{id}/requirements`<br/>What the caller must meet to open a course module they see, with whether they meet each part now | — | 200 `Requirement[]` |
| `POST /activities/course-modules/{id}/reset`<br/>Take away what people did in a course module, with their grades and their progress; what teachers prepared stays | — | 200 `Module` |
| `POST /activities/course-modules/{id}/restore`<br/>Restore a course module from the recycle bin | — | 200 `Module` |
| `GET /activities/courses/{id}/bin`<br/>The recycle bin of a course | — | 200 `BinItem[]` |
| `GET /activities/courses/{id}/course-modules`<br/>The course modules of a course, section by section, as the caller may see them | — | 200 `Module[]` |
| `GET /activities/courses/{id}/last-visits`<br/>When each of some people was last in a course: query `account`, once for each, up to a hundred | — | 200 `LastVisits` |
| `GET /activities/courses/{id}/overview`<br/>What the caller has to do in each course module of a course and, for whoever looks at the work of others, how many handed something in | — | 200 `Overview[]` |
| `POST /activities/courses/{id}/visits`<br/>Note that the caller opened a course; a guest leaves none | — | 204 — |
| `DELETE /activities/exceptions/{id}`<br/>Remove an exception | — | 204 — |
| `GET /activities/sections/{id}/conditions`<br/>The access conditions of a section | — | 200 `JSON` |
| `PUT /activities/sections/{id}/conditions`<br/>Replace the access conditions of a section; null removes them | `JSON` | 200 `JSON` |
| `GET /activities/sections/{id}/course-modules`<br/>The course modules of a section, as the caller may see them | — | 200 `Module[]` |
| `POST /activities/sections/{id}/course-modules`<br/>Add a course module of a type to a section | `JSON` | 201 `Module` |
| `PUT /activities/sections/{id}/course-modules/by-reference/{system}/{external_id}`<br/>Update the course module a system knows by an identifier; 201 when it was created in the section | `JSON` | 200 `Module` |
| `GET /activities/types`<br/>The types of activity and material this build provides | — | 200 `ActivityType[]` |

## `records`

Academic records: the grade records of a course, their categories and the grades people get.

| Operation | Takes | Answers |
| --- | --- | --- |
| `GET /records/courses/{id}/exports`<br/>The exports of grades of a course | — | 200 `Export[]` |
| `POST /records/courses/{id}/exports`<br/>Ask for an export of the grades of a course | `JSON` | 202 `Export` |
| `GET /records/courses/{id}/grader-report`<br/>A page of the grader report of a course, by name (query `search`, `active`, `limit`, `after`) | — | 200 `Report` |
| `GET /records/courses/{id}/grades/{account}`<br/>The grades of a person in a course | — | 200 `Grade[]` |
| `GET /records/courses/{id}/letters`<br/>The letters that apply to a course, if any | — | 200 `JSON` |
| `GET /records/courses/{id}/my-grades`<br/>The grades of the caller in a course | — | 200 `Grade[]` |
| `GET /records/courses/{id}/records`<br/>The categories and grade records of a course, with the scales and letters they use and how grades are shown | — | 200 `Tree` |
| `POST /records/courses/{id}/records/categories`<br/>Add a category to the records of a course | `JSON` | 201 `RecordCategory` |
| `POST /records/courses/{id}/records/items`<br/>Add a grade record to a course | `JSON` | 201 `Record` |
| `GET /records/courses/{id}/scales`<br/>The scales a course may use | — | 200 `Scale[]` |
| `GET /records/exports/{id}`<br/>An export of grades | — | 200 `Export` |
| `GET /records/my-courses`<br/>The total of the caller in each of some courses: query `course`, once for each, up to a hundred; one without a total, or whose grades the caller may not see, is left out | — | 200 `CourseTotal[]` |
| `DELETE /records/record-categories/{id}`<br/>Delete a category of records | — | 204 — |
| `PUT /records/record-categories/{id}`<br/>Replace a category of records | `JSON` | 200 `RecordCategory` |
| `POST /records/record-categories/{id}/move`<br/>Move a category of records, with everything in it, under another and/or to another place | `JSON` | 200 `RecordCategory` |
| `DELETE /records/records/{id}`<br/>Delete a grade record | — | 204 — |
| `GET /records/records/{id}`<br/>A grade record, with its version as ETag | — | 200 `Record` |
| `PUT /records/records/{id}`<br/>Replace a grade record | `JSON` | 200 `Record` |
| `DELETE /records/records/{id}/formula`<br/>Remove the formula of a record | — | 204 — |
| `GET /records/records/{id}/formula`<br/>The formula of a calculated record, if any | — | 200 `JSON` |
| `PUT /records/records/{id}/formula`<br/>Set the formula of a record | `JSON` | 200 `Formula` |
| `PUT /records/records/{id}/grades`<br/>Set grades of a record, with what changed | `JSON` | 200 `GradeChange[]` |
| `GET /records/records/{id}/grades/{account}`<br/>The grade of a person in a record, with its history | — | 200 `Detail` |
| `DELETE /records/records/{id}/grades/{account}/excluded`<br/>Count a grade in the aggregations again | — | 200 `Grade` |
| `PUT /records/records/{id}/grades/{account}/excluded`<br/>Leave a grade out of the aggregations | — | 200 `Grade` |
| `DELETE /records/records/{id}/grades/{account}/hidden`<br/>Show a hidden grade | — | 200 `Grade` |
| `PUT /records/records/{id}/grades/{account}/hidden`<br/>Hide a grade from its person until a date | `JSON` | 200 `Grade` |
| `DELETE /records/records/{id}/grades/{account}/lock`<br/>Unlock a grade | — | 200 `Grade` |
| `PUT /records/records/{id}/grades/{account}/lock`<br/>Lock a grade | — | 200 `Grade` |
| `DELETE /records/records/{id}/grades/{account}/override`<br/>Clear the override of a grade | — | 200 `GradeChange` |
| `PUT /records/records/{id}/grades/{account}/override`<br/>Override the grade of a person | `JSON` | 200 `GradeChange` |
| `DELETE /records/records/{id}/lock`<br/>Unlock a grade record | — | 200 `Record` |
| `PUT /records/records/{id}/lock`<br/>Lock a grade record against changes | — | 200 `Record` |
| `POST /records/records/{id}/move`<br/>Move a grade record to another category and/or place | `JSON` | 200 `Record` |
| `DELETE /records/scopes/{id}/letters`<br/>Remove the letters of a scope, so those of the scope above apply | — | 204 — |
| `GET /records/scopes/{id}/letters`<br/>The letters defined in a scope, if any | — | 200 `JSON` |
| `POST /records/scopes/{id}/letters`<br/>Define the letters of a scope | `JSON` | 201 `LetterSet` |
| `GET /records/scopes/{id}/scales`<br/>The scales defined in a scope | — | 200 `Scale[]` |
| `POST /records/scopes/{id}/scales`<br/>Define a scale in a scope | `JSON` | 201 `Scale` |
| `DELETE /records/scopes/{id}/scales/{code}`<br/>Stop offering a scale a scope defines; what is graded with it keeps it | — | 204 — |

## `progress`

Progress: whether a person has done what a course module asks, derived from rules and kept apart from teacher decisions.

| Operation | Takes | Answers |
| --- | --- | --- |
| `GET /progress/course-modules/{id}/exceptions`<br/>The decisions teachers took on the progress of people | — | 200 `ProgressException[]` |
| `DELETE /progress/course-modules/{id}/exceptions/{account}`<br/>Clear the decision on a person | — | 204 — |
| `PUT /progress/course-modules/{id}/exceptions/{account}`<br/>Decide the state of a person in a course module | `JSON` | 200 `ActivityState` |
| `DELETE /progress/course-modules/{id}/mark`<br/>Take back a mark by hand | — | 200 `ActivityState` |
| `PUT /progress/course-modules/{id}/mark`<br/>Mark a course module done by hand | — | 200 `ActivityState` |
| `GET /progress/course-modules/{id}/rules`<br/>The kinds of rule a course module requires to be complete | — | 200 `RuleKind[]` |
| `PUT /progress/course-modules/{id}/rules`<br/>Replace the kinds of rule a course module requires | `JSON` | 200 `RuleKind[]` |
| `GET /progress/course-modules/{id}/states/{account}`<br/>Where a person stands in a course module | — | 200 `ActivityState` |
| `GET /progress/course-modules/{id}/type-rules`<br/>The rules of its type a course module requires, and those its type offers | — | 200 `TypeRulesAnswer` |
| `PUT /progress/course-modules/{id}/type-rules`<br/>Replace the rules of its type a course module requires | `JSON` | 200 `JSON[]` |
| `POST /progress/course-modules/{id}/views`<br/>Record that the caller viewed a course module | — | 200 `ActivityState` |
| `GET /progress/courses/{id}/abilities`<br/>What the caller may do with progress in a course | — | 200 `Abilities` |
| `GET /progress/courses/{id}/course-progress`<br/>The progress of every participant in a course, a page at a time | — | 200 `PageOfCourseProgress` |
| `GET /progress/courses/{id}/course-progress/{account}`<br/>The progress of a person in a course | — | 200 `CourseProgress` |
| `GET /progress/courses/{id}/criteria`<br/>What completes a course | — | 200 `CourseCriteria` |
| `PUT /progress/courses/{id}/criteria`<br/>Replace what completes a course | `JSON` | 200 `CourseCriteria` |
| `GET /progress/courses/{id}/my-course-progress`<br/>The progress of the caller in a course | — | 200 `CourseProgress` |
| `GET /progress/courses/{id}/my-marks`<br/>The course modules of a course the caller marks done themselves, and whether they did | — | 200 `OwnMark[]` |
| `GET /progress/courses/{id}/my-progress`<br/>Where the caller stands in every course module of a course | — | 200 `ActivityState[]` |
| `GET /progress/courses/{id}/prerequisites`<br/>The courses that must be complete before a course | — | 200 `Prerequisites` |
| `PUT /progress/courses/{id}/prerequisites`<br/>Replace the prerequisites of a course | `JSON` | 200 `Prerequisites` |
| `GET /progress/courses/{id}/progress-report`<br/>A page of the progress report of a course, by name (query `search`, `active`, `completed`, `limit`, `after`) | — | 200 `ProgressReport` |
| `GET /progress/courses/{id}/rules`<br/>What each course module of a course requires to be complete | — | 200 `ModuleRules[]` |
| `GET /progress/courses/{id}/states/{account}`<br/>Where a person stands in every course module of a course | — | 200 `ActivityState[]` |
| `PUT /progress/criteria/{id}/approvals/{account}`<br/>Approve a person on a criterion that needs a person | — | 204 — |
| `GET /progress/my-courses`<br/>How far the caller has gone through each of some courses: query `course`, once for each, up to a hundred; one where progress does not follow the caller is left out | — | 200 `CourseAdvance[]` |

## `notify`

Notifications: types declared by modules, the inbox of each person and their preferences, and messaging.

| Operation | Takes | Answers |
| --- | --- | --- |
| `GET /notify/blocks`<br/>The people the caller blocked | — | 200 `JSON[]` |
| `DELETE /notify/blocks/{account}`<br/>Unblock a person | — | 204 — |
| `PUT /notify/blocks/{account}`<br/>Block a person from messaging the caller | — | 204 — |
| `GET /notify/campuses/{id}/defaults`<br/>The channels a campus turns on by default | — | 200 `CampusDefault[]` |
| `PUT /notify/campuses/{id}/defaults`<br/>Set whether a channel of a type is on by default in a campus | `JSON` | 200 `CampusDefault` |
| `GET /notify/campuses/{id}/templates`<br/>The templates a campus wrote for its notifications | — | 200 `NotificationTemplate[]` |
| `PUT /notify/campuses/{id}/templates`<br/>Write the template of a type, channel and locale | `JSON` | 200 `NotificationTemplate` |
| `POST /notify/campuses/{id}/templates/preview`<br/>How a notification would look by mail, with the brand of the campus | `JSON` | 200 `Preview` |
| `DELETE /notify/campuses/{id}/templates/{type_code}/{channel}/{locale}`<br/>Go back to the template a module ships | — | 204 — |
| `GET /notify/conversations`<br/>A page of the conversations of the caller (query `limit`, `after`) | — | 200 `PageOfConversation` |
| `POST /notify/conversations`<br/>Open a conversation with a person or a group | `JSON` | 201 `Conversation` |
| `GET /notify/conversations/{id}`<br/>A conversation of the caller | — | 200 `Conversation` |
| `DELETE /notify/conversations/{id}/membership`<br/>Leave a conversation | — | 204 — |
| `GET /notify/conversations/{id}/messages`<br/>A page of the messages of a conversation, newest first | — | 200 `PageOfMessage` |
| `POST /notify/conversations/{id}/messages`<br/>Send a message to a conversation | `JSON` | 201 `Message` |
| `PUT /notify/conversations/{id}/mute`<br/>Mute or unmute a conversation | `JSON` | 204 — |
| `POST /notify/conversations/{id}/read`<br/>Mark a conversation read up to its last message | — | 204 — |
| `GET /notify/inbox`<br/>A page of the notifications of the caller (query `limit`, `after`) | — | 200 `Inbox` |
| `POST /notify/inbox/read-all`<br/>Mark every notification of the caller read | — | 200 `ReadAll` |
| `POST /notify/inbox/{id}/read`<br/>Mark a notification read | — | 200 `Notification` |
| `DELETE /notify/messages/{id}`<br/>Delete a message the caller sent | — | 204 — |
| `GET /notify/people`<br/>The names of the people among some accounts the caller shares a conversation with (query `accounts`) | — | 200 `Person[]` |
| `GET /notify/preferences`<br/>How the caller wants each type of notification | — | 200 `Preference[]` |
| `PUT /notify/preferences/{type_code}/{channel}`<br/>Turn a channel of a type of notification on or off | `JSON` | 200 `Preference` |
| `GET /notify/push-key`<br/>The public key push subscriptions are made with | — | 200 `PushKey` |
| `GET /notify/push-subscriptions`<br/>The push subscriptions of the caller | — | 200 `PushSubscription[]` |
| `POST /notify/push-subscriptions`<br/>Register a push subscription of a browser | `JSON` | 201 `PushSubscription` |
| `DELETE /notify/push-subscriptions/{id}`<br/>Remove a push subscription | — | 204 — |
| `GET /notify/recipients`<br/>The people the caller may write to whose name holds some words (query `q`, `limit`) | — | 200 `Person[]` |

## `calendar`

Calendar: entries of campuses, courses and people, and the dates of activities.

| Operation | Takes | Answers |
| --- | --- | --- |
| `GET /calendar/agenda`<br/>What the caller sees in a window across their own entries and the calendars they follow (query `from`, `to`) | — | 200 `Agenda` |
| `GET /calendar/courses/{id}/calendar`<br/>The calendar of a course in a window | — | 200 `Item[]` |
| `GET /calendar/entries`<br/>The entries and dates the caller sees in a window (query `from`, `to`) | — | 200 `Item[]` |
| `POST /calendar/entries`<br/>Add an entry to a calendar | `JSON` | 201 `Entry` |
| `DELETE /calendar/entries/{id}`<br/>Delete an entry | — | 204 — |
| `GET /calendar/entries/{id}`<br/>An entry, with its version as ETag | — | 200 `Entry` |
| `PUT /calendar/entries/{id}`<br/>Replace an entry | `JSON` | 200 `Entry` |
| `DELETE /calendar/entries/{id}/occurrences/{at}`<br/>Restore one occurrence of a repeating entry | — | 204 — |
| `PUT /calendar/entries/{id}/occurrences/{at}`<br/>Move or cancel one occurrence of a repeating entry | `JSON` | 204 — |
| `GET /calendar/feed/{secret}`<br/>The calendar of a feed, as iCalendar | — | 200 `text/calendar` |
| `GET /calendar/feeds`<br/>The calendar feeds of the caller | — | 200 `Feed[]` |
| `POST /calendar/feeds`<br/>Make a calendar feed; its secret address is shown once | `JSON` | 201 `NewFeedAnswer` |
| `DELETE /calendar/feeds/{id}`<br/>Revoke a calendar feed | — | 204 — |
| `GET /calendar/scopes/{id}/subscriptions`<br/>The external calendars a scope subscribes to | — | 200 `Subscription[]` |
| `POST /calendar/scopes/{id}/subscriptions`<br/>Subscribe a scope to an external calendar | `JSON` | 201 `Subscription` |
| `DELETE /calendar/subscriptions/{id}`<br/>Remove a subscription with its events | — | 204 — |
| `POST /calendar/subscriptions/{id}/refresh`<br/>Read a subscription again now | — | 200 `Refreshed` |

## `reports`

Reports: those the modules offer, read a page at a time, put in a file and sent by email.

| Operation | Takes | Answers |
| --- | --- | --- |
| `GET /reports/scopes/{scope}/exports`<br/>The files the caller asked for in a campus or a course, the latest first | — | 200 `ReportExport[]` |
| `GET /reports/scopes/{scope}/reports`<br/>The reports the caller may read in a campus or a course, each with what it may be narrowed by and its columns | — | 200 `OfferedReports` |
| `GET /reports/scopes/{scope}/reports/{code}`<br/>A page of a report as the caller may read it (query `limit`, `after`, and what the report takes among `search`, `from`, `to`, `days`, `group`, `activity` and `show`) | — | 200 `ReportPage` |
| `POST /reports/scopes/{scope}/reports/{code}/exports`<br/>Ask for a report in a file, written in the background with what the caller may read then | `JSON` | 202 `ReportExport` |
| `POST /reports/scopes/{scope}/reports/{code}/messages`<br/>Write the same to everybody a report tells of now, each in their own conversation with the caller; whoever they may not write to is left out and counted | `JSON` | 200 `WrittenToMany` |
| `GET /reports/scopes/{scope}/reports/{code}/readers`<br/>Those a report may be sent to, by name, twenty at most (query `search`) | — | 200 `ReportReader[]` |
| `POST /reports/scopes/{scope}/reports/{code}/schedules`<br/>Have a report sent each week or each month to people who may read it, each with their own rights | `JSON` | 201 `ReportSchedule` |
| `GET /reports/scopes/{scope}/schedules`<br/>The reports the caller has sent in a campus or a course, the next to be sent first | — | 200 `ReportSchedule[]` |
| `DELETE /reports/scopes/{scope}/schedules/{schedule}`<br/>Stop sending a report | — | 204 — |
| `PUT /reports/scopes/{scope}/schedules/{schedule}`<br/>Change how often a report is sent, to whom or what it is narrowed by | `JSON` | 200 `ReportSchedule` |

## `privacy`

Privacy: exports of personal data answered by each module, and the policies of a campus.

| Operation | Takes | Answers |
| --- | --- | --- |
| `GET /privacy/accounts/{id}/holds`<br/>The legal holds that keep the data of an account now, for whoever decides about it | — | 200 `Hold[]` |
| `GET /privacy/campuses/{id}/requests`<br/>The requests of a campus with the names of the people, a page at a time (query `kind`, `state`, `limit`, `after`) | — | 200 `PageOfAboutPrivacyRequest` |
| `GET /privacy/holds`<br/>The legal holds, with the names of the people | — | 200 `AboutHold[]` |
| `POST /privacy/holds`<br/>Place a legal hold that keeps data from deletion | `JSON` | 201 `Hold` |
| `POST /privacy/holds/{id}/release`<br/>Release a legal hold | — | 200 `Hold` |
| `GET /privacy/policies`<br/>The published policies | — | 200 `Policy[]` |
| `POST /privacy/policies`<br/>Publish a version of a policy | `JSON` | 201 `Policy` |
| `GET /privacy/policies/pending`<br/>The policies the caller has yet to accept | — | 200 `Policy[]` |
| `POST /privacy/policies/{code}/acceptance`<br/>Accept the current version of a policy | `JSON` | 200 `Policy` |
| `GET /privacy/requests`<br/>The privacy requests about the caller and those they made about others | — | 200 `PrivacyRequest[]` |
| `POST /privacy/requests`<br/>Ask for an export or the deletion of personal data; it runs in the background | `JSON` | 202 `PrivacyRequest` |
| `GET /privacy/requests/awaiting`<br/>The deletions that wait for an approval, with the names of the people | — | 200 `AboutPrivacyRequest[]` |
| `GET /privacy/requests/{id}`<br/>A privacy request | — | 200 `PrivacyRequest` |
| `POST /privacy/requests/{id}/decision`<br/>Approve or reject a deletion | `JSON` | 200 `PrivacyRequest` |
| `GET /privacy/requests/{id}/package`<br/>The package of a finished export | — | 200 `JSON` |
| `GET /privacy/retention`<br/>How long each category of personal data is kept | — | 200 `Retention[]` |
| `PUT /privacy/retention/{category}`<br/>Set how long a category of personal data is kept | `JSON` | 200 `Retention[]` |

## `plugins`

Plugins: packages installed on a running campus, what they were granted and how they do.

| Operation | Takes | Answers |
| --- | --- | --- |
| `GET /plugins/installations`<br/>The plugins of the campus, those it was built with and those installed, by name, a page at a time (query `limit`, `after`) | — | 200 `PageOfPluginInfo` |
| `DELETE /plugins/installations/{component}`<br/>Remove a plugin with everything it keeps; the query `confirm` repeats its name | — | 204 — |
| `GET /plugins/installations/{component}`<br/>A plugin with what it was granted, what it keeps and the version that waits | — | 200 `PluginDetail` |
| `DELETE /plugins/installations/{component}/enabled`<br/>Stop a plugin; its data stays | — | 200 `PluginDetail` |
| `PUT /plugins/installations/{component}/enabled`<br/>Have a plugin run again | — | 200 `PluginDetail` |
| `GET /plugins/installations/{component}/failures`<br/>The failures of a plugin of the last days, the last one first, a page at a time (query `limit`, `after`) | — | 200 `PageOfRecorded` |
| `PUT /plugins/installations/{component}/grant`<br/>Grant what the version that waits asks for, which installs it or upgrades the plugin | `JSON` | 200 `PluginDetail` |
| `DELETE /plugins/installations/{component}/waiting`<br/>Turn down the version that waits | — | 204 — |
| `GET /plugins/names/{language}`<br/>The names and the icons of the installed plugins, with those of their settings, permissions, events and pages | — | 200 `PluginNames` |
| `POST /plugins/packages`<br/>Take a package: it is checked, and waits until what it asks for is granted | `application/octet-stream` | 201 `PluginDetail` |
| `GET /plugins/pages/{plugin}/{page}`<br/>What a page of a plugin shows (query `path`, what follows it in its address, `query`, `language`, `time_zone`) | — | 200 `PluginShown` |
| `POST /plugins/pages/{plugin}/{page}/actions/{action}`<br/>Run an action of what a page of a plugin shows | `JSON` | 200 `PluginActed` |
| `GET /plugins/publishers`<br/>The publishers whose signature is trusted | — | 200 `Publisher[]` |
| `POST /plugins/publishers`<br/>Trust a publisher | `JSON` | 201 `Publisher` |
| `DELETE /plugins/publishers/{publisher}`<br/>Trust a publisher no more; its plugins go on | — | 204 — |
| `POST /plugins/widgets/{widget}/actions/{action}`<br/>Run an action of what a widget shows at its place on a page | `JSON` | 200 `PluginActed` |
| `GET /plugins/widgets/{widget}/view`<br/>What a widget shows at its place on a page (query `page`, `scope`, `x`, `y`, `language`, `time_zone`) | — | 200 `PluginShown` |

## `activity_assignment`

Work people hand in, to be read and graded.

| Operation | Takes | Answers |
| --- | --- | --- |
| `GET /activity_assignment/assignments/{id}`<br/>An assignment as the caller finds it, by its course module: what it asks for, their work and, for whoever looks at the work of others, how everybody stands | — | 200 `ActivityAssignmentAssignment` |
| `GET /activity_assignment/assignments/{id}/submissions`<br/>The people of an assignment with where the work of each stands, by name or, with `order=handed_in`, by when they handed in (query `search`, `group`, `standing`, `order`, `limit`, `after`) | — | 200 `ActivityAssignmentWorkers` |
| `GET /activity_assignment/assignments/{id}/submissions/archive`<br/>The work of the people of the list, all of them, in a ZIP file with a folder for each (query `search`, `group`, `standing`, `order`) | — | 200 `application/zip` |
| `POST /activity_assignment/assignments/{id}/submissions/grades`<br/>Grade the work of several people at once, each with a grade by itself; what was said of their work stays, one that cannot be kept stops no other, and each tells what became of it | `JSON` | 200 `ActivityAssignmentOutcome[]` |
| `GET /activity_assignment/assignments/{id}/submissions/sheet`<br/>The people of the list, all of them, with their grades in a CSV file (query `search`, `group`, `standing`, `order` and, for spreadsheets that write `7,5`, `decimals=comma`) | — | 200 `text/csv` |
| `POST /activity_assignment/assignments/{id}/submissions/sheet`<br/>What a sheet of grades would change, by its columns `id` and `grade`; nothing changes until those grades are given | `JSON` | 200 `ActivityAssignmentPreview` |
| `GET /activity_assignment/assignments/{id}/submissions/{work}`<br/>The work of a person with its grade and what happened to it; a draft they may still change is not shown | — | 200 `ActivityAssignmentReviewing` |
| `GET /activity_assignment/assignments/{id}/submissions/{work}/around`<br/>What comes before and after the work of a person in the list, to go through it one by one (query `search`, `group`, `standing`, `order`) | — | 200 `ActivityAssignmentAround` |
| `PUT /activity_assignment/assignments/{id}/submissions/{work}/dates`<br/>Give a person other dates than the assignment, close it for them, or leave them those of the assignment again (`If-Match` with the version of their dates, 0 without any) | `JSON` | 200 `ActivityAssignmentReviewing` |
| `PUT /activity_assignment/assignments/{id}/submissions/{work}/grade`<br/>Grade the work of a person and say something of it, or take the grade away with nothing (`If-Match` with the version of the grade, 0 for the first) | `JSON` | 200 `ActivityAssignmentReviewing` |
| `POST /activity_assignment/assignments/{id}/submissions/{work}/return`<br/>Give work back to its author, who may go on with it and hand it in again | `JSON` | 200 `ActivityAssignmentReviewing` |
| `PUT /activity_assignment/assignments/{id}/work`<br/>Save the work of the caller and, when they say so or the assignment has no drafts, hand it in (`If-Match` with the version of their work, 0 for the first) | `JSON` | 200 `ActivityAssignmentAssignment` |
| `POST /activity_assignment/assignments/{id}/work/take-back`<br/>Take back what the caller handed in, while it is open and nobody graded it | — | 200 `ActivityAssignmentAssignment` |

## `activity_choice`

A question with options to choose from.

| Operation | Takes | Answers |
| --- | --- | --- |
| `GET /activity_choice/choices/{id}`<br/>A choice as the caller finds it, by its course module: its options, what they chose and the results they may see | — | 200 `ActivityChoiceChoice` |
| `PUT /activity_choice/choices/{id}/answer`<br/>Choose: the options given take the place of those chosen before, and none takes them back | `JSON` | 200 `ActivityChoiceChoice` |
| `GET /activity_choice/choices/{id}/export`<br/>Who chose what, in a CSV file | — | 200 `text/csv` |
| `GET /activity_choice/choices/{id}/options/{option}/people`<br/>Those who chose an option, by name, for whoever may read who they are (query `search`, `limit`, `after`) | — | 200 `ActivityChoiceChoosers` |
| `GET /activity_choice/choices/{id}/people`<br/>The people of a choice with what each chose, by name (query `search`, `group`, `answered`, `option`, `limit`, `after`) | — | 200 `ActivityChoiceAnswerers` |
| `PUT /activity_choice/choices/{id}/people/answers`<br/>Choose for up to 200 people, or take away what they chose with no options | `JSON` | 204 — |

## `activity_folder`

Files kept together in folders.

| Operation | Takes | Answers |
| --- | --- | --- |
| `GET /activity_folder/folders/{id}`<br/>A folder as the caller finds it, by its course module: its files and folders by path | — | 200 `ActivityFolderFolder` |
| `GET /activity_folder/folders/{id}/archive`<br/>The whole folder in a ZIP file, when it is offered | — | 200 `application/zip` |
| `POST /activity_folder/folders/{id}/entries`<br/>Add a file sent to `activity_folder.files`, numbered when its name is taken, or a folder | `JSON` | 201 `ActivityFolderEntry` |
| `DELETE /activity_folder/folders/{id}/entries/{entry}`<br/>Delete a file, or a folder with everything inside | — | 204 — |
| `PUT /activity_folder/folders/{id}/entries/{entry}`<br/>Give a file or a folder another path, with everything inside | `JSON` | 204 — |

## `activity_forum`

Discussions of the people of a course.

| Operation | Takes | Answers |
| --- | --- | --- |
| `PATCH /activity_forum/discussions/{id}`<br/>Put a discussion before the others or back among them, and close it or open it again | `JSON` | 200 `ActivityForumDiscussion` |
| `GET /activity_forum/discussions/{id}/messages`<br/>The messages of a discussion, each followed by its answers (query `limit` and one of `after`, `before`, `message` for the page with one, or `unread` for the page with the first the caller has not read) | — | 200 `ActivityForumMessages` |
| `POST /activity_forum/discussions/{id}/messages`<br/>Answer in a discussion, to a message or to the one that starts it; the same `key` again writes nothing new | `JSON` | 201 `ActivityForumMessage` |
| `POST /activity_forum/discussions/{id}/reading`<br/>Note what of a discussion was shown to the caller | `JSON` | 204 — |
| `GET /activity_forum/forums/{id}`<br/>A forum as the caller finds it, by its course module: whether they may start a discussion and for whom, and in how many there is something they have not read | — | 200 `ActivityForumForum` |
| `GET /activity_forum/forums/{id}/discussions`<br/>The discussions of a forum, those that go first and then by their last message (query `group`, `unread`, `limit`, `after`) | — | 200 `ActivityForumDiscussions` |
| `POST /activity_forum/forums/{id}/discussions`<br/>Start a discussion, or one for each of some groups; the same `key` again writes nothing new | `JSON` | 201 `JSON[]` |
| `POST /activity_forum/forums/{id}/reading`<br/>Note that the caller has read everything of a forum | — | 204 — |
| `GET /activity_forum/forums/{id}/search`<br/>The latest messages with every word of a search, up to fifty, among those the caller reads (query `search`) | — | 200 `ActivityForumFound[]` |
| `DELETE /activity_forum/messages/{id}`<br/>Delete a message, which leaves its place when it has answers; with the one that starts a discussion, all of it | — | 204 — |
| `PUT /activity_forum/messages/{id}`<br/>Change a message, and the title of the discussion with the one that starts it (`If-Match` with its version) | `JSON` | 200 `ActivityForumMessage` |
| `GET /activity_forum/messages/{id}/versions`<br/>What a message was before each change, the latest first, for whoever keeps the forum in order (query `limit`, `after`) | — | 200 `ActivityForumVersions` |

## `activity_link`

A link to another site.

| Operation | Takes | Answers |
| --- | --- | --- |
| `GET /activity_link/links/{id}`<br/>A link as the caller finds it, by its course module: its address, its site and how it opens | — | 200 `ActivityLinkLink` |
| `GET /activity_link/links/{id}/frame`<br/>The page that shows a link inside that of its activity, for a site the campus allows | — | 200 `text/html` |

## `activity_survey`

Questions to a group of people, with a name or without one.

| Operation | Takes | Answers |
| --- | --- | --- |
| `GET /activity_survey/surveys/{id}`<br/>A survey as the caller finds it, by its course module: its questions, what they wrote or answered and what they may do | — | 200 `ActivitySurveySurvey` |
| `PUT /activity_survey/surveys/{id}/draft`<br/>Keep what is written so far, without sending it | `JSON` | 204 — |
| `GET /activity_survey/surveys/{id}/export`<br/>The responses, in a CSV file (query `group`) | — | 200 `text/csv` |
| `GET /activity_survey/surveys/{id}/participation`<br/>How many people are expected to answer and how many did | — | 200 `ActivitySurveyParticipation` |
| `GET /activity_survey/surveys/{id}/people`<br/>The people of a survey with names, and whether each answered (query `search`, `group`, `answered`, `limit`, `after`) | — | 200 `ActivitySurveyRespondents` |
| `GET /activity_survey/surveys/{id}/questions`<br/>The questions as they are taken to another survey: without the files of its notes | — | 200 `ActivitySurveyQuestionSet` |
| `PUT /activity_survey/surveys/{id}/questions`<br/>Change the questions: those given, in their order, are the ones it has | `JSON` | 200 `ActivitySurveySurvey` |
| `GET /activity_survey/surveys/{id}/questions/{question}/texts`<br/>What was written to a question, in no order (query `group`, `limit`, `after`) | — | 200 `ActivitySurveyWritings` |
| `POST /activity_survey/surveys/{id}/reminders`<br/>Remind those who did not answer, at most once a day | — | 204 — |
| `GET /activity_survey/surveys/{id}/responses`<br/>The responses, each with its answers (query `group`, `account`, `limit`, `after`) | — | 200 `ActivitySurveyResponses` |
| `POST /activity_survey/surveys/{id}/responses`<br/>Send the answers; where they may be changed, they take the place of those sent before | `JSON` | 200 `ActivitySurveySurvey` |
| `DELETE /activity_survey/surveys/{id}/responses/{response}`<br/>Take a response away | — | 204 — |
| `GET /activity_survey/surveys/{id}/results`<br/>What the answers add up to, or why it is not shown (query `group`) | — | 200 `ActivitySurveyResults` |
| `GET /activity_survey/surveys/{id}/templates`<br/>The questions kept in the course and above it, and where more may be kept | — | 200 `ActivitySurveyTemplates` |
| `POST /activity_survey/surveys/{id}/templates`<br/>Keep the questions of the survey with a name, to be used again | `JSON` | 204 — |
| `DELETE /activity_survey/surveys/{id}/templates/{template}`<br/>Delete a template | — | 204 — |
| `GET /activity_survey/surveys/{id}/templates/{template}`<br/>The questions of a template | — | 200 `ActivitySurveyQuestionSet` |
