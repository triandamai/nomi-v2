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
