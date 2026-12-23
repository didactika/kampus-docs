---
title: HTTP API
description: Every operation of the HTTP API of Kampus, by module, with what it takes and answers.
sidebar:
  order: 7
---

<!-- Generated from the declarations of Kampus 0.1.0; do not edit. -->

Every path is under `/api/v1`. A server gives the complete description, with every schema, at `/api/v1/openapi.json` (see [the API description](/integrators/api-description/)); the types named here are its schemas, and those of `@kampus/sdk`. How to call it is in [calling the API](/integrators/calling-the-api/), and how a plugin adds routes in [HTTP routes](/plugin-developers/apis/http/).

## `access`

Scopes, principals, roles, grants, overrides and permission checks.

| Operation | What it does | Takes | Answers |
| --- | --- | --- | --- |
| `DELETE /access/grants/{grant}` | Take a grant back | — | 204 — |
| `GET /access/principals/{principal}/grants` | The roles a principal holds in every scope, newest first | — | 200 `GrantView[]` |
| `GET /access/roles/{role}` | A role with its values | — | 200 `RoleView` |
| `PUT /access/roles/{role}/permissions/{permission}` | Set the value a role gives a permission; null takes it away | `JSON` | 200 `RoleView` |
| `PUT /access/roles/{role}/second-factor` | Whether whoever holds a role must sign in with a second factor | `JSON` | 200 `RoleView` |
| `GET /access/scopes/{scope}/explain` | Why a principal may or may not use a permission in a scope (query `principal` and `permission`) | — | 200 `Decision` |
| `GET /access/scopes/{scope}/grants` | The roles granted in a scope itself, newest first | — | 200 `GrantView[]` |
| `POST /access/scopes/{scope}/grants` | Grant a role to a principal in a scope | `JSON` | 201 `Identified` |
| `GET /access/scopes/{scope}/overrides` | The values a scope gives permissions for roles, in place of theirs | — | 200 `OverrideView[]` |
| `PUT /access/scopes/{scope}/overrides/{role}/{permission}` | Override the value of a permission for a role in a scope and below; null takes the override away | `JSON` | 204 — |
| `GET /access/scopes/{scope}/path` | A scope and the scopes above it, nearest first, with their kinds, for whoever is signed in | — | 200 `PathScope[]` |
| `GET /access/scopes/{scope}/permissions` | Every declared permission, with what it can expose and the lowest scope where it means something | — | 200 `PermissionInfo[]` |
| `GET /access/scopes/{scope}/roles` | The roles of the campus of a scope, with their values | — | 200 `RoleView[]` |
| `POST /access/scopes/{scope}/roles` | Create a role in a campus from a template | `JSON` | 201 `RoleView` |

## `settings`

Typed settings resolved through the scope tree.

| Operation | What it does | Takes | Answers |
| --- | --- | --- | --- |
| `GET /settings/scopes/{scope}` | The settings a scope may set and the caller may change, with their values, origins and locks (query `q`) | — | 200 `ScopeSetting[]` |
| `DELETE /settings/scopes/{scope}/{key}` | Remove the value a scope sets, so it comes from above again | — | 200 `ScopeSetting` |
| `GET /settings/scopes/{scope}/{key}` | A setting of a scope | — | 200 `ScopeSetting` |
| `PUT /settings/scopes/{scope}/{key}` | Set a setting in a scope, and lock it for the scopes below; `If-Match` carries its version, 0 when the scope sets none | `JSON` | 200 `ScopeSetting` |
| `GET /settings/scopes/{scope}/{key}/history` | The changes of a setting in a scope, newest first | — | 200 `SettingChange[]` |

## `identity`

Accounts, credentials, sign-in, second factors, sessions and API tokens.

| Operation | What it does | Takes | Answers |
| --- | --- | --- | --- |
| `GET /identity/accounts/{id}` | An account, with its version as ETag | — | 200 `Account` |
| `POST /identity/accounts/{id}/invitation` | Send the invitation of an account again, with a new link | — | 202 — |
| `GET /identity/accounts/{id}/references` | The identifiers systems give an account | — | 200 `ExternalReference[]` |
| `DELETE /identity/accounts/{id}/references/{system}` | Remove the identifier a system gave an account | — | 204 — |
| `PUT /identity/accounts/{id}/references/{system}` | Give an account the identifier a system uses for it | `JSON` | 200 `ExternalReference[]` |
| `DELETE /identity/accounts/{id}/sessions` | Sign an account out everywhere | — | 200 `Ended` |
| `GET /identity/accounts/{id}/sessions` | The open sessions of an account, newest first | — | 200 `SessionSummary[]` |
| `DELETE /identity/accounts/{id}/sessions/{session}` | End one session of an account | — | 204 — |
| `GET /identity/accounts/{id}/tokens` | The API tokens of an account, newest first | — | 200 `TokenSummary[]` |
| `POST /identity/accounts/{id}/tokens` | Create an API token for an account; shown this once | `JSON` | 201 `NewToken` |
| `POST /identity/accounts/{id}/transitions` | Suspend, reactivate or delete an account | `JSON` | 204 — |
| `POST /identity/auth/confirm` | Confirm a sign-up with its link and the password chosen | `JSON` | 204 — |
| `POST /identity/auth/email/confirm` | Confirm a new email with its link | `JSON` | 204 — |
| `POST /identity/auth/invitations/accept` | Accept an invitation with its link and the password chosen | `JSON` | 204 — |
| `GET /identity/auth/oidc/{provider}/callback` | Finish a sign-in with what the provider sent back | — | 200 `SignInAnswer` |
| `GET /identity/auth/oidc/{provider}/start` | Send the browser to the provider to sign in | — | 303 — |
| `GET /identity/auth/options` | How people come into the campus: whether they may sign up, and the providers they sign in through | — | 200 `SignInOptions` |
| `POST /identity/auth/recovery` | Send a recovery link; the answer is the same whether the email has an account | `JSON` | 202 — |
| `POST /identity/auth/recovery/complete` | Complete a recovery with a new password | `JSON` | 204 — |
| `POST /identity/auth/recovery/needs` | What completing a recovery needs besides its link | `JSON` | 200 `RecoveryNeeds` |
| `POST /identity/auth/second-factor` | Complete a sign-in with a second factor | `JSON` | 200 `SignInAnswer` |
| `POST /identity/auth/second-factor/email-code` | Send a code by email for a pending sign-in | `JSON` | 202 — |
| `POST /identity/auth/sign-in` | Sign in with a credential; a second factor may follow | `JSON` | 200 `SignInAnswer` |
| `POST /identity/auth/sign-out` | Close the session of the cookie | — | 204 — |
| `POST /identity/auth/sign-up` | Sign up with an email; the answer is the same whether it has an account | `JSON` | 202 — |
| `POST /identity/auth/step-up` | Prove the password again to raise the session for sensitive changes | `JSON` | 200 `SteppedUp` |
| `GET /identity/campuses/{campus}/accounts` | The accounts of a campus, newest first, a page at a time (query `q`, `status`, `kind`, `limit`, `after`) | — | 200 `Page` |
| `POST /identity/campuses/{campus}/accounts` | Invite a person to a campus, or create them active with a password chosen for them | `JSON` | 201 `Identified2` |
| `GET /identity/campuses/{campus}/accounts/by-reference/{system}/{external_id}` | The account a system knows by an identifier in a campus | — | 200 `Account` |
| `POST /identity/campuses/{campus}/accounts/transitions` | Suspend, reactivate or delete several accounts of a campus, each on its own | `JSON` | 200 `Outcome[]` |
| `GET /identity/campuses/{campus}/identity-providers` | The identity providers of a campus | — | 200 `Provider[]` |
| `POST /identity/campuses/{campus}/identity-providers` | Add an identity provider to a campus | `JSON` | 201 `Identified3` |
| `POST /identity/campuses/{campus}/service-accounts` | Create a service account for an integration | `JSON` | 201 `Identified2` |
| `GET /identity/me` | The account of the caller, with its version as ETag | — | 200 `Account` |
| `POST /identity/me/email` | Change the email; a link to the new one confirms it | `JSON` | 202 — |
| `GET /identity/me/identity-links` | The identities of providers linked to the account | — | 200 `IdentityLink[]` |
| `POST /identity/me/identity-links` | Link an identity a provider vouched for to the account | `JSON` | 204 — |
| `DELETE /identity/me/identity-links/{id}` | Take an identity of a provider away from the account | — | 204 — |
| `POST /identity/me/password` | Change the password, proving the current one | `JSON` | 204 — |
| `POST /identity/me/recovery-codes` | A new set of recovery codes, replacing the old ones | — | 201 `RecoveryCodes` |
| `GET /identity/me/second-factors` | The second factors of the caller | — | 200 `SecondFactor[]` |
| `POST /identity/me/second-factors/email` | Add codes by email as a second factor | `JSON` | 201 `Added` |
| `POST /identity/me/second-factors/totp` | A new secret for an authenticator app, to confirm | — | 200 `TotpSetup` |
| `POST /identity/me/second-factors/totp/confirm` | Add an authenticator app with a code it shows | `JSON` | 201 `Added` |
| `DELETE /identity/me/second-factors/{id}` | Remove a second factor | — | 204 — |
| `GET /identity/me/sessions` | The open sessions of the caller | — | 200 `SessionSummary[]` |
| `DELETE /identity/me/sessions/{id}` | Close a session of the caller | — | 204 — |
| `GET /identity/me/tokens` | The API tokens of the caller | — | 200 `TokenSummary[]` |
| `POST /identity/me/tokens` | Create an API token; shown this once | `JSON` | 201 `NewToken` |
| `DELETE /identity/me/tokens/{id}` | Revoke an API token of the caller | — | 204 — |
| `DELETE /identity/tokens/{id}` | Revoke an API token of any account | — | 204 — |

## `files`

Uploads, de-duplicated storage and permission-checked serving of files.

| Operation | What it does | Takes | Answers |
| --- | --- | --- | --- |
| `GET /files/content/{id}` | The content behind a signed link | — | 200 `application/octet-stream` |
| `GET /files/files/{id}` | A file the caller may read | — | 200 `File` |
| `GET /files/files/{id}/conversions/{kind}` | A conversion of a file, such as its thumbnail; 202 while it is queued | — | 200 `Conversion` |
| `POST /files/files/{id}/url` | A signed link that reads the file for a few minutes | — | 200 `SignedUrl` |
| `GET /files/people/{id}/quota` | How much the files of a person may take, and take | — | 200 `Quota` |
| `PUT /files/people/{id}/quota` | Set the limit of a person; no limit with null | `JSON` | 200 `Quota` |
| `GET /files/scopes/{scope}/quota` | How much the files of a scope may take, and take | — | 200 `Quota` |
| `PUT /files/scopes/{scope}/quota` | Set the limit of a scope; no limit with null | `JSON` | 200 `Quota` |
| `POST /files/uploads` | Open an upload into an area of a scope | `JSON` | 201 `Upload` |
| `POST /files/uploads/{id}` | Complete an upload into a file | — | 201 `File` |
| `PUT /files/uploads/{id}` | Send the content of an open upload | `application/octet-stream` | 200 `Upload` |

## `customise`

Terminology, feature flags, custom fields, layouts, menus and themes resolved through the scope tree.

| Operation | What it does | Takes | Answers |
| --- | --- | --- | --- |
| `GET /customise/field-kinds` | The kinds of entity custom fields can be added to in this build | — | 200 `FieldKindInfo[]` |
| `DELETE /customise/fields/{id}` | Delete a custom field with its values | — | 204 — |
| `GET /customise/fields/{id}` | A custom field | — | 200 `Field` |
| `GET /customise/imports/{id}` | An import with its differences | — | 200 `Import` |
| `POST /customise/imports/{id}/apply` | Apply a previewed import | — | 200 `Import` |
| `GET /customise/languages` | The languages installed on the site and the one the campus of the request speaks by default | — | 200 `Languages` |
| `GET /customise/lists` | The sizes of page lists of the campus of the request offer when they set none of their own | — | 200 `Lists` |
| `GET /customise/rule-vocabulary` | The events that trigger rules and the actions rules take in this build | — | 200 `RuleVocabulary` |
| `DELETE /customise/rules/{id}` | Delete a rule | — | 204 — |
| `GET /customise/rules/{id}` | A rule, with its version as ETag | — | 200 `Rule` |
| `PUT /customise/rules/{id}` | Replace a rule | `JSON` | 200 `Rule` |
| `GET /customise/rules/{id}/runs` | The last runs of a rule | — | 200 `RuleRun[]` |
| `GET /customise/scopes/{scope}/brand` | The name, the logo and the mark that apply in a scope, with links to read them | — | 200 `Brand` |
| `PUT /customise/scopes/{scope}/brand/{kind}` | Set the logo or the mark of a scope from an uploaded file, or take it away with null | `JSON` | 204 — |
| `GET /customise/scopes/{scope}/fields` | The custom fields of a kind of entity in a scope (query `kind`) | — | 200 `Field[]` |
| `POST /customise/scopes/{scope}/fields` | Create a custom field in a scope | `JSON` | 201 `Field` |
| `GET /customise/scopes/{scope}/flags` | The features of a scope, on or off | — | 200 `Flag[]` |
| `GET /customise/scopes/{scope}/flags/{code}` | A feature of a scope | — | 200 `Flag` |
| `PUT /customise/scopes/{scope}/flags/{code}` | Turn a feature of a scope on or off, and lock it | `JSON` | 200 `Flag` |
| `POST /customise/scopes/{scope}/imports` | Preview the import of a package into a scope | `JSON` | 201 `Import` |
| `DELETE /customise/scopes/{scope}/layouts/{page_kind}` | Go back to the layout the scope inherits | — | 200 `Layout` |
| `GET /customise/scopes/{scope}/layouts/{page_kind}` | The layout of a kind of page in a scope, or previewed as a person (query `for`) | — | 200 `Layout` |
| `PUT /customise/scopes/{scope}/layouts/{page_kind}` | Place widgets on the grid of a kind of page | `JSON` | 200 `Layout` |
| `DELETE /customise/scopes/{scope}/menus/{kind}` | Go back to the menu the scope inherits | — | 200 `Menu` |
| `GET /customise/scopes/{scope}/menus/{kind}` | A navigation menu of a scope | — | 200 `Menu` |
| `PUT /customise/scopes/{scope}/menus/{kind}` | Replace the items of a navigation menu | `JSON` | 200 `Menu` |
| `POST /customise/scopes/{scope}/packages` | Export the customisation of a scope as a package | `JSON` | 200 `Exported` |
| `GET /customise/scopes/{scope}/rules` | The rules of a scope | — | 200 `Rule[]` |
| `POST /customise/scopes/{scope}/rules` | Create a rule in a scope | `JSON` | 201 `Rule` |
| `GET /customise/scopes/{scope}/templates` | The page templates of a page kind a scope gives (query `page_kind`), then those of the scopes above it | — | 200 `Listed` |
| `POST /customise/scopes/{scope}/templates` | Create a page template in a scope | `JSON` | 201 `Template` |
| `PUT /customise/scopes/{scope}/templates/order` | Put the page templates of a page kind of a scope in a new order | `JSON` | 200 `Listed` |
| `GET /customise/scopes/{scope}/terms` | Every term of a scope in a language (query `language`), with where each word comes from | — | 200 `Term[]` |
| `DELETE /customise/scopes/{scope}/terms/{code}` | Take back the name a scope gave a term (query `language`) | — | 200 `Term` |
| `GET /customise/scopes/{scope}/terms/{code}` | A term of a scope in a language (query `language`) | — | 200 `Term` |
| `PUT /customise/scopes/{scope}/terms/{code}` | Rename a term in a scope | `JSON` | 200 `Term` |
| `DELETE /customise/scopes/{scope}/theme` | Go back to the theme the scope inherits | — | 200 `Theme` |
| `GET /customise/scopes/{scope}/theme` | The theme of a scope | — | 200 `Theme` |
| `PUT /customise/scopes/{scope}/theme` | Set the tokens of the theme of a scope | `JSON` | 200 `Theme` |
| `GET /customise/scopes/{scope}/theme.css` | The theme of a scope as CSS custom properties | — | 200 `text/css` |
| `DELETE /customise/templates/{id}` | Delete a page template with its arrangement and its audiences | — | 204 — |
| `GET /customise/templates/{id}` | A page template with its audiences | — | 200 `Template` |
| `PUT /customise/templates/{id}` | Rename a page template | `JSON` | 200 `Template` |
| `POST /customise/templates/{id}/apply` | Discard in the background the own arrangements of the pages a page template reaches | — | 202 `Applied` |
| `PUT /customise/templates/{id}/audiences` | Replace whom or what a page template reaches | `JSON` | 200 `Template` |
| `GET /customise/templates/{id}/layout` | The arrangement of a page template | — | 200 `Layout` |
| `PUT /customise/templates/{id}/layout` | Place widgets on the grid of a page template | `JSON` | 200 `Layout` |
| `GET /customise/templates/{id}/reach` | How many people or pages a page template reaches, and how many have their own arrangement | — | 200 `Reach` |

## `users`

Profiles, preferences and system groups.

| Operation | What it does | Takes | Answers |
| --- | --- | --- | --- |
| `DELETE /users/accounts/{id}/picture` | Take away the picture of an account | — | 204 — |
| `GET /users/accounts/{id}/picture` | The file of the picture of an account | — | 200 `PictureFile` |
| `GET /users/accounts/{id}/profile` | The profile of an account, with its version as ETag | — | 200 `Profile` |
| `PUT /users/accounts/{id}/profile` | Replace the profile of an account | `JSON` | 200 `Profile` |
| `GET /users/campuses/{campus}/system-groups/by-reference/{system}/{external_id}` | The group a system knows by an identifier in a campus | — | 200 `SystemGroup` |
| `DELETE /users/me/picture` | Remove the picture of the caller | — | 204 — |
| `PUT /users/me/picture` | Set the picture of the caller from an uploaded file | `JSON` | 204 — |
| `GET /users/me/preferences` | The preferences of the caller, with their defaults | — | 200 `JSON` |
| `PATCH /users/me/preferences` | Set some preferences of the caller; null clears one | `JSON` | 204 — |
| `GET /users/me/profile` | The profile of the caller, with its version as ETag | — | 200 `Profile` |
| `PUT /users/me/profile` | Replace the profile of the caller | `JSON` | 200 `Profile` |
| `GET /users/scopes/{scope}/system-groups` | The system groups of a scope, by name, with how many people each holds | — | 200 `GroupSummary[]` |
| `POST /users/scopes/{scope}/system-groups` | Create a system group in a scope | `JSON` | 201 `Identified4` |
| `PUT /users/scopes/{scope}/system-groups/by-reference/{system}/{external_id}` | The group a system knows by an identifier; 201 when it was created in the scope | `JSON` | 200 `Identified4` |
| `GET /users/system-groups/{id}` | A system group | — | 200 `SystemGroup` |
| `POST /users/system-groups/{id}/apply-rule` | Apply the rule of a group to its members now | — | 200 `Applied2` |
| `GET /users/system-groups/{id}/members` | The members of a system group | — | 200 `Member2[]` |
| `DELETE /users/system-groups/{id}/members/{account}` | Remove a member | — | 204 — |
| `PUT /users/system-groups/{id}/members/{account}` | Add a member by hand | — | 204 — |
| `GET /users/system-groups/{id}/references` | The identifiers systems give a group | — | 200 `ExternalReference[]` |
| `DELETE /users/system-groups/{id}/references/{system}` | Remove the identifier a system gave a group | — | 204 — |
| `PUT /users/system-groups/{id}/references/{system}` | Give a group the identifier a system uses for it | `JSON` | 200 `ExternalReference[]` |

## `courses`

Categories, courses, sections, groups and group sets.

| Operation | What it does | Takes | Answers |
| --- | --- | --- | --- |
| `GET /courses/campuses/{campus}/catalogue` | A page of the courses of a campus the caller sees, with facets counted over those that match: query `q` (every word, ignoring case and accents), `category` (with its subcategories), `state`, `language` and `field.<code>` (each repeated: any value of one, all of them), `sort` (an order the catalogue offers), `page` (from 1), `size` (a size offered, or 0 for every course up to 500), `search` (a saved search to start from) and `locale` (the reader's language) | — | 200 `Catalogue` |
| `DELETE /courses/campuses/{campus}/catalogue/config` | Remove the lists the campus sets, which then takes those of the scopes above | — | 200 `CatalogueConfig` |
| `GET /courses/campuses/{campus}/catalogue/config` | The facets, fields of a card and orders of the catalogue of a campus, with where each list comes from | — | 200 `CatalogueConfig` |
| `PUT /courses/campuses/{campus}/catalogue/config` | Replace the lists the campus sets for its catalogue; a list left empty is the one of the scopes above | `JSON` | 200 `CatalogueConfig` |
| `GET /courses/campuses/{campus}/categories` | Categories under a parent (query `parent`, the top when absent), as the caller sees them | — | 200 `Category[]` |
| `POST /courses/campuses/{campus}/categories` | Create a category under a parent and at a place | `JSON` | 201 `Category` |
| `PUT /courses/campuses/{campus}/categories/by-reference/{system}/{external_id}` | Update the category a system knows by an identifier; 201 when it was created last under its parent | `JSON` | 200 `Category` |
| `GET /courses/campuses/{campus}/saved-searches` | The saved searches of the catalogue of a campus, in their order | — | 200 `SavedSearch[]` |
| `POST /courses/campuses/{campus}/saved-searches` | Add a saved search to the catalogue of a campus, after its others | `JSON` | 201 `SavedSearch` |
| `PUT /courses/campuses/{campus}/saved-searches/order` | Put the saved searches of a campus in a new order, naming each once | `JSON` | 200 `SavedSearch[]` |
| `GET /courses/campuses/{campus}/{kind}/by-reference/{system}/{external_id}` | The record of a kind a system knows by an identifier in a campus | — | 200 `Found` |
| `PUT /courses/categories/{category}/courses/by-reference/{system}/{external_id}` | Update the course a system knows by an identifier; 201 when it was created last in the category | `JSON` | 200 `Course` |
| `DELETE /courses/categories/{id}` | Delete an empty category | — | 204 — |
| `GET /courses/categories/{id}` | A category the caller sees, with its version as ETag | — | 200 `Category` |
| `PUT /courses/categories/{id}` | Replace the name, code, description and visibility of a category | `JSON` | 200 `Category` |
| `GET /courses/categories/{id}/catalogue` | A page of the courses of a category and its subcategories, with the query of the catalogue of a campus | — | 200 `Catalogue` |
| `DELETE /courses/categories/{id}/catalogue/config` | Remove the lists the category sets, which then takes those of the scopes above | — | 200 `CatalogueConfig` |
| `GET /courses/categories/{id}/catalogue/config` | The facets, fields of a card and orders of the catalogue of a category, with where each list comes from | — | 200 `CatalogueConfig` |
| `PUT /courses/categories/{id}/catalogue/config` | Replace the lists the category sets for its catalogue; a list left empty is the one of the scopes above | `JSON` | 200 `CatalogueConfig` |
| `GET /courses/categories/{id}/courses` | Courses of a category the caller sees | — | 200 `Course[]` |
| `POST /courses/categories/{id}/courses` | Create a course as a draft, with its first section | `JSON` | 201 `Course` |
| `POST /courses/categories/{id}/move` | Move a category under another parent and/or between two siblings | `JSON` | 200 `Category` |
| `GET /courses/categories/{id}/saved-searches` | The saved searches of the catalogue of a category, those of the scopes above first | — | 200 `SavedSearch[]` |
| `POST /courses/categories/{id}/saved-searches` | Add a saved search to the catalogue of a category, after its others | `JSON` | 201 `SavedSearch` |
| `PUT /courses/categories/{id}/saved-searches/order` | Put the saved searches of a category in a new order, naming each once | `JSON` | 200 `SavedSearch[]` |
| `GET /courses/courses/{id}` | A course with its owners, with its version as ETag | — | 200 `WithOwners` |
| `PUT /courses/courses/{id}` | Replace the names, code, summary, layout, dates and visibility of a course | `JSON` | 200 `Course` |
| `GET /courses/courses/{id}/fields` | The custom fields that apply to a course, with the values the caller sees | — | 200 `FieldEntry[]` |
| `PUT /courses/courses/{id}/fields/{code}` | Set the value of a custom field of a course, or clear it with null | `JSON` | 200 `FieldEntry` |
| `GET /courses/courses/{id}/group-sets` | The group sets of a course with their groups | — | 200 `GroupSet[]` |
| `POST /courses/courses/{id}/group-sets` | Create a group set | `JSON` | 201 `GroupSet` |
| `GET /courses/courses/{id}/groups` | The groups of a course the caller may see | — | 200 `Group[]` |
| `POST /courses/courses/{id}/groups` | Create a group, optionally limited to a section | `JSON` | 201 `Group` |
| `POST /courses/courses/{id}/move` | Move a course to another category and/or another place | `JSON` | 200 `Course` |
| `GET /courses/courses/{id}/sections` | The sections of a course the caller sees, depth first | — | 200 `Section[]` |
| `POST /courses/courses/{id}/sections` | Add a section under a parent and at a place among its siblings | `JSON` | 201 `Section` |
| `PUT /courses/courses/{id}/state` | Publish, take back to draft, archive, unarchive or schedule deletion | `JSON` | 200 `Course` |
| `DELETE /courses/group-sets/{id}/groups/{group}` | Take a group out of a set | — | 204 — |
| `PUT /courses/group-sets/{id}/groups/{group}` | Put a group of the same course in a set | — | 204 — |
| `DELETE /courses/groups/{id}` | Delete a group | — | 204 — |
| `GET /courses/groups/{id}` | A group the caller sees, with its version as ETag | — | 200 `Group` |
| `PUT /courses/groups/{id}` | Replace a group | `JSON` | 200 `Group` |
| `GET /courses/groups/{id}/members` | The members of a group with their origin | — | 200 `Member[]` |
| `POST /courses/groups/{id}/members` | Add a participant to a group by hand | `JSON` | 204 — |
| `DELETE /courses/groups/{id}/members/{account}` | Remove a manual membership | — | 204 — |
| `DELETE /courses/saved-searches/{id}` | Delete a saved search | — | 204 — |
| `GET /courses/saved-searches/{id}` | A saved search, with its version as ETag | — | 200 `SavedSearch` |
| `PUT /courses/saved-searches/{id}` | Replace a saved search | `JSON` | 200 `SavedSearch` |
| `DELETE /courses/sections/{id}` | Delete a section with the sections in it, recoverably | — | 204 — |
| `GET /courses/sections/{id}` | A section the caller sees, with its version as ETag | — | 200 `Section` |
| `PUT /courses/sections/{id}` | Replace the title, summary and visibility of a section | `JSON` | 200 `Section` |
| `POST /courses/sections/{id}/move` | Move a section with its subtree under another parent and/or place | `JSON` | 200 `Section` |
| `POST /courses/sections/{id}/restore` | Restore a deleted section with the sections deleted with it | — | 200 `Section` |
| `GET /courses/{kind}/{id}/references` | The identifiers systems give a record (kind: categories, courses, sections, groups, group-sets) | — | 200 `ExternalReference[]` |
| `DELETE /courses/{kind}/{id}/references/{system}` | Remove the identifier a system gave a record | — | 204 — |
| `PUT /courses/{kind}/{id}/references/{system}` | Give a record the identifier a system uses for it | `JSON` | 200 `ExternalReference[]` |

## `enrol`

Method instances, enrolments and requests to join.

| Operation | What it does | Takes | Answers |
| --- | --- | --- | --- |
| `GET /enrol/campuses/{campus}/enrolments/by-reference/{system}/{external_id}` | The enrolment a system knows by an identifier in a campus | — | 200 `Enrolment` |
| `GET /enrol/courses/{id}/door` | What the caller finds at the door of a course: whether they are in, what they must do first and the ways in they may take | — | 200 `Door` |
| `GET /enrol/courses/{id}/enrolment-instances` | The enrolment instances of a course | — | 200 `Instance[]` |
| `POST /enrol/courses/{id}/enrolment-instances` | Add an enrolment instance to a course | `JSON` | 201 `Instance` |
| `GET /enrol/courses/{id}/enrolment-requests` | The pending enrolment requests of a course | — | 200 `NamedRequest[]` |
| `GET /enrol/courses/{id}/participants` | The enrolments of a course (query `active`) | — | 200 `Participant[]` |
| `DELETE /enrol/enrolment-instances/{id}` | Delete an enrolment instance with its enrolments | — | 204 — |
| `GET /enrol/enrolment-instances/{id}` | An enrolment instance, with its version as ETag | — | 200 `Instance` |
| `PUT /enrol/enrolment-instances/{id}` | Replace the settings of an enrolment instance | `JSON` | 200 `Instance` |
| `POST /enrol/enrolment-instances/{id}/enrolments` | Enrol people by hand, with an answer per person | `JSON` | 200 `Enrolled[]` |
| `PUT /enrol/enrolment-instances/{id}/enrolments/by-reference/{system}/{external_id}` | Update the enrolment a system knows by an identifier; 201 when it was created in the instance | `JSON` | 200 `Enrolment` |
| `PUT /enrol/enrolment-instances/{id}/keys` | Set or clear the enrolment key of a self instance | `JSON` | 204 — |
| `POST /enrol/enrolment-instances/{id}/self` | Enrol the caller; 202 when it becomes a request | `JSON` | 201 `Joined` |
| `POST /enrol/enrolment-instances/{id}/sync` | Synchronise an instance with its source now | — | 200 `Synced` |
| `DELETE /enrol/enrolment-requests/{id}` | Withdraw the caller's own enrolment request | — | 204 — |
| `PUT /enrol/enrolment-requests/{id}/decision` | Approve or reject an enrolment request | `JSON` | 200 `Request` |
| `DELETE /enrol/enrolments/{id}` | Remove an enrolment | — | 204 — |
| `GET /enrol/enrolments/{id}` | An enrolment, with its version as ETag | — | 200 `Enrolment` |
| `PUT /enrol/enrolments/{id}` | Change the period or status of an enrolment | `JSON` | 200 `Enrolment` |
| `GET /enrol/enrolments/{id}/references` | The identifiers systems give an enrolment | — | 200 `ExternalReference[]` |
| `DELETE /enrol/enrolments/{id}/references/{system}` | Remove the identifier a system gave an enrolment | — | 204 — |
| `PUT /enrol/enrolments/{id}/references/{system}` | Give an enrolment the identifier a system uses for it | `JSON` | 200 `ExternalReference[]` |
| `GET /enrol/me/requests` | The requests of the caller that wait for a decision | — | 200 `OwnRequest[]` |

## `activities`

Course modules: activities and materials placed in the sections of a course.

| Operation | What it does | Takes | Answers |
| --- | --- | --- | --- |
| `GET /activities/campuses/{campus}/course-modules/by-reference/{system}/{external_id}` | The course module a system knows by an identifier in a campus | — | 200 `Module` |
| `DELETE /activities/course-modules/{id}` | Put a course module in the recycle bin (query `remove_conditions` takes away the conditions that depend on it) | — | 204 — |
| `GET /activities/course-modules/{id}` | A course module available to the caller, with its version as ETag | — | 200 `Module` |
| `PUT /activities/course-modules/{id}` | Replace a course module | `JSON` | 200 `Module` |
| `DELETE /activities/course-modules/{id}/bin` | Remove for good a course module waiting in the recycle bin | — | 204 — |
| `GET /activities/course-modules/{id}/conditions` | The access conditions of a course module | — | 200 `JSON` |
| `PUT /activities/course-modules/{id}/conditions` | Replace the access conditions of a course module; null removes them | `JSON` | 200 `JSON` |
| `POST /activities/course-modules/{id}/copy` | Copy a course module to a section | `JSON` | 201 `Module` |
| `GET /activities/course-modules/{id}/effective-values/{account}` | The settings of a course module as they apply to a person | — | 200 `Values` |
| `GET /activities/course-modules/{id}/exceptions` | The exceptions of a course module | — | 200 `Exception[]` |
| `PUT /activities/course-modules/{id}/exceptions/accounts/{account}` | Give a person an exception to the settings of a course module | `JSON` | 200 `Exception` |
| `PUT /activities/course-modules/{id}/exceptions/groups/{group}` | Give a group an exception to the settings of a course module | `JSON` | 200 `Exception` |
| `GET /activities/course-modules/{id}/file` | The file of a material | — | 200 `MaterialFile` |
| `PUT /activities/course-modules/{id}/file` | Make an uploaded file the file of a material | `JSON` | 200 `MaterialFile` |
| `POST /activities/course-modules/{id}/move` | Move a course module to another section and/or place | `JSON` | 200 `Module` |
| `GET /activities/course-modules/{id}/references` | The identifiers systems give a course module | — | 200 `ExternalReference[]` |
| `DELETE /activities/course-modules/{id}/references/{system}` | Remove the identifier a system gave a course module | — | 204 — |
| `PUT /activities/course-modules/{id}/references/{system}` | Give a course module the identifier a system uses for it | `JSON` | 200 `ExternalReference[]` |
| `POST /activities/course-modules/{id}/restore` | Restore a course module from the recycle bin | — | 200 `Module` |
| `GET /activities/courses/{id}/bin` | The recycle bin of a course | — | 200 `BinItem[]` |
| `DELETE /activities/exceptions/{id}` | Remove an exception | — | 204 — |
| `GET /activities/sections/{id}/conditions` | The access conditions of a section | — | 200 `JSON` |
| `PUT /activities/sections/{id}/conditions` | Replace the access conditions of a section; null removes them | `JSON` | 200 `JSON` |
| `GET /activities/sections/{id}/course-modules` | The course modules of a section, as the caller may see them | — | 200 `Module[]` |
| `POST /activities/sections/{id}/course-modules` | Add a course module of a type to a section | `JSON` | 201 `Module` |
| `PUT /activities/sections/{id}/course-modules/by-reference/{system}/{external_id}` | Update the course module a system knows by an identifier; 201 when it was created in the section | `JSON` | 200 `Module` |
| `GET /activities/types` | The types of activity and material this build provides | — | 200 `ActivityType[]` |

## `records`

Academic records: the grade records of a course, their categories and the grades people get.

| Operation | What it does | Takes | Answers |
| --- | --- | --- | --- |
| `GET /records/courses/{id}/exports` | The exports of grades of a course | — | 200 `Export[]` |
| `POST /records/courses/{id}/exports` | Ask for an export of the grades of a course | `JSON` | 202 `Export` |
| `GET /records/courses/{id}/grader-report` | A page of the grader report of a course (query `limit`, `after`) | — | 200 `Report` |
| `GET /records/courses/{id}/grades/{account}` | The grades of a person in a course | — | 200 `Grade[]` |
| `GET /records/courses/{id}/letters` | The letters that apply to a course, if any | — | 200 `JSON` |
| `GET /records/courses/{id}/my-grades` | The grades of the caller in a course | — | 200 `Grade[]` |
| `GET /records/courses/{id}/records` | The tree of categories and grade records of a course | — | 200 `Tree` |
| `POST /records/courses/{id}/records/categories` | Add a category to the records of a course | `JSON` | 201 `Category2` |
| `POST /records/courses/{id}/records/items` | Add a grade record to a course | `JSON` | 201 `Record` |
| `GET /records/courses/{id}/scales` | The scales a course may use | — | 200 `Scale[]` |
| `GET /records/exports/{id}` | An export of grades | — | 200 `Export` |
| `DELETE /records/record-categories/{id}` | Delete a category of records | — | 204 — |
| `PUT /records/record-categories/{id}` | Replace a category of records | `JSON` | 200 `Category2` |
| `DELETE /records/records/{id}` | Delete a grade record | — | 204 — |
| `GET /records/records/{id}` | A grade record, with its version as ETag | — | 200 `Record` |
| `PUT /records/records/{id}` | Replace a grade record | `JSON` | 200 `Record` |
| `DELETE /records/records/{id}/formula` | Remove the formula of a record | — | 204 — |
| `GET /records/records/{id}/formula` | The formula of a calculated record, if any | — | 200 `JSON` |
| `PUT /records/records/{id}/formula` | Set the formula of a record | `JSON` | 200 `Formula` |
| `PUT /records/records/{id}/grades` | Set grades of a record, with what changed | `JSON` | 200 `GradeChange[]` |
| `GET /records/records/{id}/grades/{account}` | The grade of a person in a record, with its history | — | 200 `Detail` |
| `DELETE /records/records/{id}/grades/{account}/excluded` | Count a grade in the aggregations again | — | 200 `Grade` |
| `PUT /records/records/{id}/grades/{account}/excluded` | Leave a grade out of the aggregations | — | 200 `Grade` |
| `DELETE /records/records/{id}/grades/{account}/hidden` | Show a hidden grade | — | 200 `Grade` |
| `PUT /records/records/{id}/grades/{account}/hidden` | Hide a grade from its person until a date | `JSON` | 200 `Grade` |
| `DELETE /records/records/{id}/grades/{account}/lock` | Unlock a grade | — | 200 `Grade` |
| `PUT /records/records/{id}/grades/{account}/lock` | Lock a grade | — | 200 `Grade` |
| `DELETE /records/records/{id}/grades/{account}/override` | Clear the override of a grade | — | 200 `GradeChange` |
| `PUT /records/records/{id}/grades/{account}/override` | Override the grade of a person | `JSON` | 200 `GradeChange` |
| `DELETE /records/records/{id}/lock` | Unlock a grade record | — | 200 `Record` |
| `PUT /records/records/{id}/lock` | Lock a grade record against changes | — | 200 `Record` |
| `GET /records/scopes/{id}/letters` | The letters defined in a scope, if any | — | 200 `JSON` |
| `POST /records/scopes/{id}/letters` | Define the letters of a scope | `JSON` | 201 `LetterSet` |
| `GET /records/scopes/{id}/scales` | The scales defined in a scope | — | 200 `Scale[]` |
| `POST /records/scopes/{id}/scales` | Define a scale in a scope | `JSON` | 201 `Scale` |

## `progress`

Progress: whether a person has done what a course module asks, derived from rules and kept apart from teacher decisions.

| Operation | What it does | Takes | Answers |
| --- | --- | --- | --- |
| `GET /progress/course-modules/{id}/exceptions` | The decisions teachers took on the progress of people | — | 200 `Exception2[]` |
| `DELETE /progress/course-modules/{id}/exceptions/{account}` | Clear the decision on a person | — | 204 — |
| `PUT /progress/course-modules/{id}/exceptions/{account}` | Decide the state of a person in a course module | `JSON` | 200 `ActivityState` |
| `DELETE /progress/course-modules/{id}/mark` | Take back a mark by hand | — | 200 `ActivityState` |
| `PUT /progress/course-modules/{id}/mark` | Mark a course module done by hand | — | 200 `ActivityState` |
| `GET /progress/course-modules/{id}/rules` | The kinds of rule a course module requires to be complete | — | 200 `RuleKind[]` |
| `PUT /progress/course-modules/{id}/rules` | Replace the kinds of rule a course module requires | `JSON` | 200 `RuleKind[]` |
| `GET /progress/course-modules/{id}/states/{account}` | Where a person stands in a course module | — | 200 `ActivityState` |
| `GET /progress/course-modules/{id}/type-rules` | The rules of its type a course module requires, and those its type offers | — | 200 `TypeRulesAnswer` |
| `PUT /progress/course-modules/{id}/type-rules` | Replace the rules of its type a course module requires | `JSON` | 200 `JSON[]` |
| `POST /progress/course-modules/{id}/views` | Record that the caller viewed a course module | — | 200 `ActivityState` |
| `GET /progress/courses/{id}/abilities` | What the caller may do with progress in a course | — | 200 `Abilities` |
| `GET /progress/courses/{id}/course-progress` | The progress of every participant in a course | — | 200 `CourseProgress[]` |
| `GET /progress/courses/{id}/course-progress/{account}` | The progress of a person in a course | — | 200 `CourseProgress` |
| `GET /progress/courses/{id}/criteria` | What completes a course | — | 200 `CourseCriteria` |
| `PUT /progress/courses/{id}/criteria` | Replace what completes a course | `JSON` | 200 `CourseCriteria` |
| `GET /progress/courses/{id}/my-course-progress` | The progress of the caller in a course | — | 200 `CourseProgress` |
| `GET /progress/courses/{id}/my-marks` | The course modules of a course the caller marks done themselves, and whether they did | — | 200 `OwnMark[]` |
| `GET /progress/courses/{id}/my-progress` | Where the caller stands in every course module of a course | — | 200 `ActivityState[]` |
| `GET /progress/courses/{id}/prerequisites` | The courses that must be complete before a course | — | 200 `Prerequisites` |
| `PUT /progress/courses/{id}/prerequisites` | Replace the prerequisites of a course | `JSON` | 200 `Prerequisites` |
| `GET /progress/courses/{id}/progress-report` | A page of the progress report of a course (query `limit`, `after`) | — | 200 `ProgressReport` |
| `GET /progress/courses/{id}/rules` | What each course module of a course requires to be complete | — | 200 `ModuleRules[]` |
| `GET /progress/courses/{id}/states/{account}` | Where a person stands in every course module of a course | — | 200 `ActivityState[]` |
| `PUT /progress/criteria/{id}/approvals/{account}` | Approve a person on a criterion that needs a person | — | 204 — |

## `notify`

Notifications: types declared by modules, the inbox of each person and their preferences, and messaging.

| Operation | What it does | Takes | Answers |
| --- | --- | --- | --- |
| `GET /notify/blocks` | The people the caller blocked | — | 200 `JSON[]` |
| `DELETE /notify/blocks/{account}` | Unblock a person | — | 204 — |
| `PUT /notify/blocks/{account}` | Block a person from messaging the caller | — | 204 — |
| `GET /notify/campuses/{id}/defaults` | The channels a campus turns on by default | — | 200 `CampusDefault[]` |
| `PUT /notify/campuses/{id}/defaults` | Set whether a channel of a type is on by default in a campus | `JSON` | 200 `CampusDefault` |
| `GET /notify/campuses/{id}/templates` | The templates a campus wrote for its notifications | — | 200 `Template2[]` |
| `PUT /notify/campuses/{id}/templates` | Write the template of a type, channel and locale | `JSON` | 200 `Template2` |
| `POST /notify/campuses/{id}/templates/preview` | How a notification would look by mail, with the brand of the campus | `JSON` | 200 `Preview` |
| `DELETE /notify/campuses/{id}/templates/{type_code}/{channel}/{locale}` | Go back to the template a module ships | — | 204 — |
| `GET /notify/conversations` | A page of the conversations of the caller (query `limit`, `after`) | — | 200 `Page2` |
| `POST /notify/conversations` | Open a conversation with a person or a group | `JSON` | 201 `Conversation` |
| `GET /notify/conversations/{id}` | A conversation of the caller | — | 200 `Conversation` |
| `DELETE /notify/conversations/{id}/membership` | Leave a conversation | — | 204 — |
| `GET /notify/conversations/{id}/messages` | A page of the messages of a conversation, newest first | — | 200 `Page3` |
| `POST /notify/conversations/{id}/messages` | Send a message to a conversation | `JSON` | 201 `Message` |
| `PUT /notify/conversations/{id}/mute` | Mute or unmute a conversation | `JSON` | 204 — |
| `POST /notify/conversations/{id}/read` | Mark a conversation read up to its last message | — | 204 — |
| `GET /notify/inbox` | A page of the notifications of the caller (query `limit`, `after`) | — | 200 `Inbox` |
| `POST /notify/inbox/read-all` | Mark every notification of the caller read | — | 200 `ReadAll` |
| `POST /notify/inbox/{id}/read` | Mark a notification read | — | 200 `Notification` |
| `DELETE /notify/messages/{id}` | Delete a message the caller sent | — | 204 — |
| `GET /notify/people` | The names of the people among some accounts the caller shares a conversation with (query `accounts`) | — | 200 `Person[]` |
| `GET /notify/preferences` | How the caller wants each type of notification | — | 200 `Preference[]` |
| `PUT /notify/preferences/{type_code}/{channel}` | Turn a channel of a type of notification on or off | `JSON` | 200 `Preference` |
| `GET /notify/push-key` | The public key push subscriptions are made with | — | 200 `PushKey` |
| `GET /notify/push-subscriptions` | The push subscriptions of the caller | — | 200 `PushSubscription[]` |
| `POST /notify/push-subscriptions` | Register a push subscription of a browser | `JSON` | 201 `PushSubscription` |
| `DELETE /notify/push-subscriptions/{id}` | Remove a push subscription | — | 204 — |
| `GET /notify/recipients` | The people the caller may write to whose name holds some words (query `q`, `limit`) | — | 200 `Person[]` |

## `calendar`

Calendar: entries of campuses, courses and people, and the dates of activities.

| Operation | What it does | Takes | Answers |
| --- | --- | --- | --- |
| `GET /calendar/agenda` | What the caller sees in a window across their own entries and the calendars they follow (query `from`, `to`) | — | 200 `Agenda` |
| `GET /calendar/courses/{id}/calendar` | The calendar of a course in a window | — | 200 `Item[]` |
| `GET /calendar/entries` | The entries and dates the caller sees in a window (query `from`, `to`) | — | 200 `Item[]` |
| `POST /calendar/entries` | Add an entry to a calendar | `JSON` | 201 `Entry` |
| `DELETE /calendar/entries/{id}` | Delete an entry | — | 204 — |
| `GET /calendar/entries/{id}` | An entry, with its version as ETag | — | 200 `Entry` |
| `PUT /calendar/entries/{id}` | Replace an entry | `JSON` | 200 `Entry` |
| `DELETE /calendar/entries/{id}/occurrences/{at}` | Restore one occurrence of a repeating entry | — | 204 — |
| `PUT /calendar/entries/{id}/occurrences/{at}` | Move or cancel one occurrence of a repeating entry | `JSON` | 204 — |
| `GET /calendar/feed/{secret}` | The calendar of a feed, as iCalendar | — | 200 `text/calendar` |
| `GET /calendar/feeds` | The calendar feeds of the caller | — | 200 `Feed[]` |
| `POST /calendar/feeds` | Make a calendar feed; its secret address is shown once | `JSON` | 201 `NewFeedAnswer` |
| `DELETE /calendar/feeds/{id}` | Revoke a calendar feed | — | 204 — |
| `GET /calendar/scopes/{id}/subscriptions` | The external calendars a scope subscribes to | — | 200 `Subscription[]` |
| `POST /calendar/scopes/{id}/subscriptions` | Subscribe a scope to an external calendar | `JSON` | 201 `Subscription` |
| `DELETE /calendar/subscriptions/{id}` | Remove a subscription with its events | — | 204 — |
| `POST /calendar/subscriptions/{id}/refresh` | Read a subscription again now | — | 200 `Refreshed` |

## `privacy`

Privacy: exports of personal data answered by each module, and the policies of a campus.

| Operation | What it does | Takes | Answers |
| --- | --- | --- | --- |
| `GET /privacy/accounts/{id}/holds` | The legal holds that keep the data of an account now, for whoever decides about it | — | 200 `Hold[]` |
| `GET /privacy/campuses/{id}/requests` | The requests of a campus with the names of the people, a page at a time (query `kind`, `state`, `limit`, `after`) | — | 200 `Page4` |
| `GET /privacy/holds` | The legal holds, with the names of the people | — | 200 `About2[]` |
| `POST /privacy/holds` | Place a legal hold that keeps data from deletion | `JSON` | 201 `Hold` |
| `POST /privacy/holds/{id}/release` | Release a legal hold | — | 200 `Hold` |
| `GET /privacy/policies` | The published policies | — | 200 `Policy[]` |
| `POST /privacy/policies` | Publish a version of a policy | `JSON` | 201 `Policy` |
| `GET /privacy/policies/pending` | The policies the caller has yet to accept | — | 200 `Policy[]` |
| `POST /privacy/policies/{code}/acceptance` | Accept the current version of a policy | `JSON` | 200 `Policy` |
| `GET /privacy/requests` | The privacy requests about the caller and those they made about others | — | 200 `Request2[]` |
| `POST /privacy/requests` | Ask for an export or the deletion of personal data; it runs in the background | `JSON` | 202 `Request2` |
| `GET /privacy/requests/awaiting` | The deletions that wait for an approval, with the names of the people | — | 200 `About[]` |
| `GET /privacy/requests/{id}` | A privacy request | — | 200 `Request2` |
| `POST /privacy/requests/{id}/decision` | Approve or reject a deletion | `JSON` | 200 `Request2` |
| `GET /privacy/requests/{id}/package` | The package of a finished export | — | 200 `JSON` |
| `GET /privacy/retention` | How long each category of personal data is kept | — | 200 `Retention[]` |
| `PUT /privacy/retention/{category}` | Set how long a category of personal data is kept | `JSON` | 200 `Retention[]` |
