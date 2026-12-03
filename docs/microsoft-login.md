# Microsoft login

Koko Launcher signs in with the Microsoft device code flow. You open a page, type a short code, and the launcher gets a token. Microsoft sign-in is optional: offline profiles (`koko account add-offline NAME`) work without it, but online-mode servers and Realms need a Microsoft account.

## The client id problem

Any app that signs in to Minecraft needs an Azure application (client) id. Koko Launcher does not ship one, because an id has to be registered by a real Microsoft account and then approved by Mojang. Until the author registers one, you set your own:

1. Create an app in the Azure portal (Microsoft Entra ID, App registrations). Choose "Personal Microsoft accounts only" and turn on "Allow public client flows".
2. Ask Mojang to approve the app for the Minecraft API at https://aka.ms/AppRegInfo. Without approval the last step of the login (`login_with_xbox`) answers with an error, and Koko Launcher shows that as "the app id may not be approved yet".
3. Put the id in Settings, or in the `KOKO_MS_CLIENT_ID` environment variable.

## Status

The chain (device code, token, Xbox Live, XSTS, Minecraft services, ownership check, profile) is implemented and tested against a local mock server that returns the documented replies. It has **never run against the real Microsoft or Mojang servers**, because no approved client id exists yet.

Refresh tokens are kept in the operating system keychain, never in a plain file.
