---
title: Your account
description: Signing up, signing in, and everything My account holds - your profile, your password, second factors, sessions, your email, linked accounts and API tokens.
sidebar:
  order: 8
---

<!-- covers: signUp, signIn, setUpSecondFactor, editProfile, chooseLanguage, openHelp -->

Available since 0.1.0.

## Getting an account

Your campus either invites you, or lets you sign up with your email. When it lets you sign up, the sign-in page says **New here?** and offers **Create an account**: write your email, accept the policies of the campus if it has any, and choose **Create the account**.

Either way you receive a link by email: open it and choose your password. An invitation link lasts 7 days and a sign-up link 24 hours; each works once. If a sign-up link expired, sign up again; if it was an invitation, ask your campus to send it again.

The page answers the same whether or not the email already has an account, so nobody can find out who has one. If yours already had one, the message you receive says so.

## Your password

Your campus sets the rules; by default a password has at least 12 characters and may not contain your username or your email. A password never contains spaces. Several words you remember, joined by hyphens or other signs, make a good password. The form tells you as you type when the password has a space or the two copies differ. Nobody at your campus can see it, and Kampus never sends it to you.

## Signing in

![The sign-in page of the campus, with a field for the username or email and another for the password](../../../assets/guides/en/sign-in.png)

Sign in with your username or your email and your password. When you cannot sign in, Kampus does not say whether the account exists or the password was wrong, on purpose. After a few failed tries you have to wait a little before trying again, and after many failed tries sign-in locks for a while.

## Signing in with your organisation

When your campus connects a provider, such as your organisation's single sign-on, the sign-in page shows a button for it: **Continue with** and its name. The first time, your campus may ask you to confirm by signing in with your Kampus password; you then receive an email saying the provider was linked. Your second factor is still asked.

If you already have an account, you can also link the provider yourself, in [Linked accounts](#linked-accounts).

## The policies of the campus

If your campus has published policies you have not accepted yet, or a new version of one, you see them as soon as you sign in. Read each one and choose **Accept** to go on, or **Sign out**. You can read them again whenever you want in [your data](/learners/your-data/#policies-you-accept).

## My account

Open your menu, at the end of the bar, and choose **My account**. It has four tabs:

| Tab | What it holds |
| --- | --- |
| **Profile** | Your names, your picture, your language and your time zone |
| **Security** | Your password, two-step verification and your open sessions |
| **Access** | Your email, the accounts of other services you sign in with, and your API tokens |
| **Privacy** | A copy of your data, the deletion of your account and the policies you accepted. See [Your data](/learners/your-data/) |

## Your profile

Your profile holds your given and family names, how you are shown, your language and your time zone. You change it yourself; administrators of your campus can change it too. If someone changed it while you were editing, Kampus asks you to reload instead of overwriting their change.

Your preferences, such as how often you receive summaries, belong to the parts of Kampus that offer them; each one has a default until you choose.

## Language and help

Kampus speaks the language of your profile; until you choose one, it uses the language of your browser when the campus offers it. A course given in a language shows its pages in that one; what is around them stays in yours. Dates and numbers follow your language and your time zone. On every screen, the help icon of the bar opens the guide that explains it, when your campus links its handbook.

## Changing your email

![The Access tab of the account, with the email and the API tokens](../../../assets/guides/en/account-access.png)

1. In **Access**, choose **Change the email**.
2. Write the **New email** and choose **Send the link**. If you signed in more than 15 minutes ago, Kampus asks for your password first.
3. Open the link that arrives at the new address.

The new address is used only once you open the link; until then the page says that it waits to be confirmed. Kampus also tells the current address about the change. If you sign in with your email, you sign in with the new one from then on.

## Linked accounts

When your campus connects a provider, **Access** also has **Linked accounts**: the accounts of other services you may sign in with, and when each one was last used.

- **Link an account of** the provider takes you to it. Sign in there; when you come back, choose **Link the account**.
- **Unlink** stops you from signing in with that account. If it is your only way to sign in, Kampus asks you to set a password first.

An account of a provider can be linked to one person of the campus only.

## API tokens

A token lets an application act on your behalf, for example a timetable that reads your calendar. In **Access**, **Issue a token** asks for a name that reminds you what it is for, the permissions it carries and the day it expires, 90 days later unless you choose another. A token never does more than you can do yourself.

The token is shown once, when it is issued: **Copy** it, keep it where the application needs it, and choose **Done**. Nobody can show it again. The list tells you when each one was last used; **Revoke** those no longer in use, and any you think someone else has seen.

You see this only if your campus lets you issue tokens.

## Sessions

Each browser or app you sign in with has its own session. A session ends after 8 hours without use, after 7 days at the latest, or when you sign out. **Open sessions**, in **Security**, lists yours; **Close session** ends one you do not recognise.

## Changing your password

In **Security**, **Change password** needs your current one, and, when you signed in more than 15 minutes ago, confirming your password first. Changing it ends every session and API token you had, on every device, and you receive an email about it.

## Second factors

A second factor protects your account even if someone learns your password. In **Security**, **Two-step verification** lets you add:

- an authenticator app, with **Add authenticator app**: scan the QR code with the app and type the six-digit code it shows;
- codes by email, with **Add codes by email**: at sign-in, Kampus sends an eight-digit code to your email, valid for 10 minutes.

When you add your first factor you receive ten recovery codes. They are shown only once: keep them somewhere safe. Each one works once, in place of your second factor, for example if you lose your phone. **New recovery codes** creates a new set at any time, which replaces the old one. If you have neither your factor nor a code, ask your campus: whoever manages its accounts can remove your second factors, and you receive an email when they do.

Once you have a second factor, every sign-in asks for it. Each sign-in accepts one attempt: after a wrong code you write your password again. If your campus or one of your roles requires a second factor and you have none yet, you set it up while signing in: scan the code with an authenticator app, or write its key in the app, enter the code the app shows, and save your recovery codes before you go on. Adding or removing a factor needs your password again when you signed in more than 15 minutes ago, and you receive an email each time.

## Recovering access

If you forget your password, choose **Forgotten your password?** on the sign-in page and ask for a recovery link with your email; it lasts 30 minutes. When your account has a second factor, you must give a code from your app or a recovery code before choosing a new password; a code by email does not count, since the link already came by email. Recovering access ends every session and API token you had, and you sign in again with the new password. You can ask for three links an hour at most.
