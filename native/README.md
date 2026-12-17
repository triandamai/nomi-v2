# Native apps

## Backend URL

The repo never stores the backend URL. Every build reads it from the `nomi.apiUrl` Gradle property, then from the
`NOMI_API_URL` environment variable. Release builds need `https://`.

- Your machine: add `nomi.apiUrl=https://…` to `~/.gradle/gradle.properties`.
- A local backend (nomi-server listens on 8080):
  - Android emulator: `-Pnomi.apiUrl.debug=http://10.0.2.2:8080`
  - desktop run: `NOMI_API_URL=http://localhost:8080` (or `-Dnomi.apiUrl=…`, which wins)
  - iOS: the `NOMI_API_URL` build setting
- One release build against another backend: `-Pnomi.apiUrl.release=https://…`.
- CI: `native.yml` uses the `STAGING_NATIVE_API_URL` secret; `native-release.yml` uses `STAGING_NATIVE_API_URL` for
  `native-v…-stagingN` tags and `NATIVE_API_URL` for `native-v…` tags.

## Native Google Sign-In

Google OAuth client IDs are configured at build time (never committed):

- **Android (Credential Manager):** set `nomi.googleWebClientId` (or `NOMI_GOOGLE_WEB_CLIENT_ID`) to the Web OAuth
  client ID (`serverClientId`).
- **Desktop (localhost loopback PKCE):** set `nomi.googleDesktopClientId` (or `NOMI_GOOGLE_DESKTOP_CLIENT_ID`), and
  optionally `nomi.googleDesktopClientSecret` (or `NOMI_GOOGLE_DESKTOP_CLIENT_SECRET`).
- **iOS (`GoogleSignIn-iOS`):** set the Xcode build settings `NOMI_GOOGLE_IOS_CLIENT_ID`, `NOMI_GOOGLE_WEB_CLIENT_ID`,
  and `NOMI_GOOGLE_IOS_URL_SCHEME` (the reversed iOS client ID), then regenerate `iosApp.xcodeproj` with `xcodegen generate`.

