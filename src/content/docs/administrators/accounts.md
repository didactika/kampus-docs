---
title: Accounts
description: Inviting people, the lifecycle of an account, deletion with a grace period, service accounts, and the ways of joining and signing in.
sidebar:
  order: 2
---

<!-- covers: manageAccountLifecycle, editProfile, registerApiClient -->

Available since 0.1.0.

**Administration › People › Accounts** lists the people of the campus. Find them by name, username or email, with the words in any order and with or without accents, or by status, and open one to see it in full. With several chosen, you change their status, give them a role or add them to a group together.

![The list of accounts, with the search, the filters by status and kind, and the buttons to invite and to create an account](../../../assets/guides/en/accounts.png)

- **Invite a person** sends an email with a link to choose a password.
- **Create account** creates one that is active at once, with the password you choose.
- The menu beside them has **Invite several people**, from a list or a file, and **Create a service account**.

The page of an account has these tabs:

| Tab | What it has |
| --- | --- |
| **Profile** | The names, how they are shown, the language, the time zone and the picture |
| **Roles** | The roles held, and where. **Assign a role in the campus** gives one that counts in every category and course |
| **Security** | Their second factors, to [take them away](#taking-second-factors-away) when they lost them, and where they are signed in, to end a session |
| **External identifiers** | The identifiers other systems give the person |
| **Tokens** | The API tokens of the account, to issue and revoke them |

An account belongs to one campus. Its username and its email are unique in the campus, and capital letters do not count: `Ana@Example.org` and `ana@example.org` are the same account.

## Statuses

| Status | Meaning |
| --- | --- |
| Invited | A manager invited the person; the invitation link lets them choose a password |
| Waiting for confirmation | The person signed up; the link sent to their email confirms the account |
| Active | The person can sign in |
| Suspended | The person cannot sign in; every session and API token ended at once |
| To be deleted | The person cannot sign in, and the account is deleted when the grace period ends. It can still be kept |
| Deleted | Personal data was erased; only a pseudonym remains, so records keep pointing to it |

Every change of status keeps who made it, when and why. You cannot change the status of your own account.

## Inviting people

With `identity.account.invite` you invite a person by email, and optionally a username (the email is used otherwise). They receive a link valid for 7 days to choose their password; the link works once. If it expired or got lost, open the account and choose **Send the invitation again**. Kampus never creates, sends or shows a password.

When the campus allows self sign-up, visitors create their own account from the sign-in page; they confirm it from the link sent to their email, valid for 24 hours.

## Taking second factors away

Someone who changed their phone and lost their recovery codes can no longer finish signing in. With `identity.second_factor.reset`, which administrators and managers have:

1. Make sure that it is the person who asks for it, by a way other than an email you just received: whoever knows their password could be asking in their name.
2. Open their account and choose **Security**.
3. Press **Remove the second factors** and confirm. If you signed in more than 15 minutes ago, you write your password first.

Every second factor and recovery code is removed and all their sessions end. Kampus tells the person by email and writes it in the audit log. They sign in with their password, and set up a second factor again if the campus or one of their roles requires one.

You cannot do it for someone who has permissions that you do not have, nor for yourself: your own are in [your account](/learners/your-account/#second-factors).

## Ways of joining and signing in

**Administration › People › Access methods** lists the ways people join the campus and sign in. Open one to set it up:

| Method | What it does |
| --- | --- |
| **Registration by email** | Lets visitors create their own account. It is off until you turn it on |
| **Invitation** | Always available: you invite, and the link of the invitation works for the days you set |
| **Identity providers** | People sign in with the account of their institution. See [below](#identity-providers) |
| **Guests** | What someone who has not signed in may see: the permissions of the guest role |

If the campus has [policies](/administrators/policies/), whoever signs up accepts them first.

## Suspending and reactivating

With `identity.account.suspend` you suspend an account with a reason, and reactivate it later. While suspended, the person cannot sign in and loses every permission. When two administrators change the same account at the same time, the second change is refused instead of overwriting the first.

## Deleting

With `identity.account.delete` you schedule a deletion. The account is suspended at once and deleted when the grace period ends (14 days by default). Until then **Keep the account** cancels the deletion, and reactivating the account cancels it too. When a person asks for the deletion of their own data, you decide in [Privacy](/administrators/deletion-and-holds/) instead.

When the deletion runs, the account's personal data is erased: email, username, password, second factors, sessions, API tokens and the sign-in log. The account stays as a tombstone with a pseudonym such as `deleted-3f9a1c2b7e0d`, so grades and contributions keep a valid reference. The email can then be used for a new account.

## Profiles of people

With `users.profile.update_any` you change the profile of anyone in your campus: names, how they are shown, language and time zone. The change is checked against the version you read, so it never overwrites a change made meanwhile, and the person sees the new values at once.

## Service accounts

A service account is for an integration, not a person. It has no password and cannot sign in: it acts only with API tokens, and holds only the roles you give it. Create one with `identity.account.invite`; create and revoke its tokens in the **Tokens** tab of its page, with `identity.token.manage_any`. A token is shown once, when it is issued.

## Identity providers

With `identity.provider.manage` you connect an OpenID Connect provider (your organisation's single sign-on, for example) to the campus. In **Access methods › Identity providers**, **Add a provider** asks for:

| Field | What to write |
| --- | --- |
| **Name** | What the button says: "Continue with" and this name |
| **Issuer** | The address of the provider, such as `https://login.example.org` |
| **Client ID** and **Client secret** | Those the provider gave you. The secret is stored encrypted and never shown again |
| **Linking to accounts** | How the first link is made; see below |

The sign-in page then shows its button, and people who already have an account can link the provider themselves in **My account › Access**.

A person's account at the provider is linked to their Kampus account once, by the provider's own identifier for it, and from then on that link is used. **Linking to accounts** says how the first link is made:

| Choice | First sign-in through the provider |
| --- | --- |
| Only the account already linked to the provider | Nothing is linked at sign-in: only links made before work |
| The account with the same verified email | Links to the active account with the same email, only when the provider says the email is verified |
| Ask the person to confirm the account | The person confirms by signing in with their Kampus password; then the link is made |

Kampus never links to an account just because the email matches an unverified one. Signing in through a provider asks for the second factor like any other sign-in, and suspended accounts cannot sign in through a provider either.

## System groups

**Administration › People › System groups** gathers people of the campus or of a category, for enrolment and reports. With `users.system_group.manage` you create one with a code and a name, and its members come from three origins:

| Origin | How |
| --- | --- |
| By hand | You add and remove people yourself |
| By rule | The group compares a profile field (given or family name, language, time zone) with a value; applying the rule adds who matches and removes who no longer does |
| By sync | Another part of Kampus, or an integration, keeps the list |

Each origin removes only the memberships it added: removing someone you added by hand leaves them in the group if the rule also includes them, and applying the rule never removes people you added.

## Identity permissions

| Permission | What it allows | Default roles |
| --- | --- | --- |
| `identity.account.invite` | Invite people and create service accounts | Administrators, Manager |
| `identity.account.suspend` | Suspend and reactivate accounts | Administrators, Manager |
| `identity.account.delete` | Schedule and cancel deletions | Administrators |
| `identity.account.read` | Read the accounts of the campus | Administrators, Manager |
| `identity.provider.manage` | Configure identity providers | Administrators |
| `identity.token.manage_own` | Create and revoke one's own API tokens | Administrators, Manager, Authenticated user |
| `identity.token.manage_any` | Create and revoke the tokens of any account | Administrators |
| `users.profile.update_own` | Edit one's own profile and preferences | Everyone |
| `users.profile.update_any` | Edit anyone's profile and preferences | Administrators, Manager |
| `users.system_group.manage` | Create system groups and manage their members | Administrators, Manager |
| `identity.policy.manage` | Change the identity policy of the platform or a campus | Administrators |

Every active person holds the **Authenticated user** role in their campus.

## Default policy

| Setting | Default |
| --- | --- |
| Self sign-up | Off |
| Shortest password | 12 characters, and it may not contain the username or the email |
| Confirmation link | 24 hours |
| Invitation link | 7 days |
| Session | Ends after 8 hours without use, and after 7 days at the latest |
| Sensitive operations | Need the password again when the last sign-in is older than 15 minutes |
| API tokens | 90 days by default, one year at most |
| Deletion grace period | 14 days |
| Failed sign-ins | After 3, each new try waits longer; after 10, sign-in locks for 15 minutes |

Each row is a setting (`identity.self_sign_up`, `identity.password_min_length`, `identity.confirmation_hours`, `identity.invitation_days`, `identity.session_idle_hours`, `identity.session_lifetime_days`, `identity.step_up_minutes`, `identity.token_default_days`, `identity.token_max_days`, `identity.deletion_grace_days`, `identity.throttle_slow_after`, `identity.throttle_lock_after`, `identity.throttle_lock_minutes` and others) that you change for the whole platform or for one campus with `identity.policy.manage`, which administrators hold. A value set for the platform and locked holds for every campus.
