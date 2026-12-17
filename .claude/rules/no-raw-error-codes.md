# No Raw Error Codes in UI (Critical)

User-facing alerts, banners, toasts, form errors, and empty/error screens must **never** display raw HTTP status numbers or internal backend error identifiers.

## Forbidden in user-facing UI
- Raw HTTP status codes (`400`, `401`, `403`, `404`, `409`, `410`, `429`, `500`, `502`, `503`)
- Combined status/code strings (`404`, `429 · too_many_codes`, `502 · email_failed`, `google · unavailable`, `502 from Nomi's server`)
- Internal error slugs or exception details (`ERR_*`, `ECONNREFUSED`, SQL/Rust error strings, stack traces)

## Required instead
1. Map status codes and internal error keys to **plain human copy** in `messages/en.json` and `messages/id.json`.
2. State **what happened** and **what the user can do next** (e.g. `"Couldn't sign you in. Check your email or try again."` + Retry button).
3. Keep raw HTTP status codes and internal slugs in **server logs** or internal server-to-client enum keys only — never render them into the DOM.
4. Preserve user input (such as composer drafts and uploaded files) when a request fails.
