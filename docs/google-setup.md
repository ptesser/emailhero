# Connecting Google accounts

Written for whoever installs Email Enhancer. You set up Google once, then connect as many accounts
as you like with the normal Google sign-in.

## Once: create your Google client

The app has no Google project of its own: it uses one that you create, so nobody else is involved.

1. Open the [Google Cloud console](https://console.cloud.google.com/) and create a project.
2. In **APIs & Services > Library**, enable the **Gmail API**.
3. In **Google Auth Platform**, fill in the app name and your email, then choose the audience:
   - **Internal**, offered only to Google Workspace organizations: every account of the
     organization can connect, and no other.
   - **External**: any account, once you add its address under **Audience > Test users**.
4. In **Clients**, create a client of type **Desktop app**. Copy its ID and its secret.
5. In Email Enhancer, open **Accounts**, paste both and save. They go to the keychain of your
   system.

**External projects in "Testing"**: Google ends the access after 7 days, and you have to connect the
account again.

## For each account

1. Choose **Connect a Google account**. Your browser opens on the Google sign-in page.
2. Choose the account. For an External project Google warns that it has not verified the app: the
   project is yours, so you can continue.
3. Allow the app to read and change your mail, and confirm.
4. Close the tab and go back to the app.

The app never sees your password. Google calls the permission "read, compose and send", and it
cannot delete mail for good. The app only reads the mail and marks it read or unread.

An account connected before the app marked the mail read stays read only: connect it again from
**Accounts** to let the app mark it on Gmail too.

## Removing an account

**Accounts > Remove** forgets the access and the downloaded mail on this computer. You choose whether
tags and notes are kept, to come back when you connect the account again, or deleted for good.

To withdraw the permission on Google too, remove the app from
[your Google account's connections](https://myaccount.google.com/connections).

## When it does not work

| Message | What to do |
|---|---|
| The Gmail API is not enabled | Repeat step 2, then wait a few minutes |
| Google refused the request | Check the client ID and the secret, and that the type is Desktop app |
| Google shows "Access blocked" or error 403 | Add the address to the test users (step 3) |
| The permission was not granted | Connect again and allow the permission |
