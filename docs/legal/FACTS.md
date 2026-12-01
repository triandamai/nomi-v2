# Nomi: facts for the legal documents (internal, from the code on main, 30 Nov 2026)

Every document must match these facts. Where a fact is missing, write a clearly marked placeholder like Jl. Satria II No. 148, Desa/Kelurahan Grogol, Kec. Grogol Petamburan, Kota Adm. Jakarta Barat, Provinsi DKI Jakarta, Kode Pos 11460 or [KEPUTUSAN: …] — never invent.

## Operator
- Legal entity: PT Gak Kemahalan Gak Kemurahan. NIB: 2906260084705. Address: Jl. Satria II No. 148, Desa/Kelurahan Grogol, Kec. Grogol Petamburan, Kota Adm. Jakarta Barat, Provinsi DKI Jakarta, Kode Pos 11460. Contact for privacy, the Pejabat Pelindung Data Pribadi (PDP officer) and complaints: legal@nomi.build.
- Product: Nomi (nomi.build; the app at app.nomi.build): an AI assistant ("crew" of AI agents: Nomi, Rena the planner, Sora the designer, Koda the developer, and others) that chats, remembers, sets reminders, tracks money, connects Google/GitHub/Hevy, and builds and publishes web apps for its users. Users are in Indonesia; the UI is in Bahasa Indonesia and English.
- Minimum age: 18. No age check beyond a statement at sign-up. Accounts found to belong to a child are closed.

## STEALTH NAMING RULE (mandatory)
Never name these in any document: Shipyard, boat.dev, Relay, trian.space. Describe them by role and country only:
- "infrastruktur hosting aplikasi kami" / "our app-hosting infrastructure" (hosts apps users publish, their databases and secret values; also hosts Nomi);
- "lingkungan eksekusi kode" / "the code-execution environment" (sandboxes that run project code);
- country: [LOKASI SERVER HOSTING — konfirmasi]. Database location: [LOKASI DATABASE — konfirmasi].
Third parties may be named: the AI model providers, embedding providers, ElevenLabs, Tavily/Serper/Brave (web search), Google, GitHub, Hevy, Xendit, DOKU, Apple (APNs), Google Firebase (FCM), web-push services of browsers, the email (SMTP) provider [NAMA PENYEDIA EMAIL — konfirmasi], the object-storage provider (Biznet NEO Object Storage, Indonesia).

## Personal data processed
- Account: email, password (hashed, Argon2), Google account ID and email (Google sign-in), chat-channel identities.
- Profile & settings: display name, username, avatar, optional location and public-profile switches, timezone, language, notification and email preferences, quiet hours.
- Devices: platform, push token, brand, model, OS; web-push subscriptions.
- Chats: messages and their content (text, files, images, voice notes), versions, the agents' working events, file notes, chat summaries.
- Memory: facts the AI remembers about the user (text + vector embeddings) and a free-text profile. The user can view, correct, forget and export memory (JSON).
- Files & voice: attachments the user uploads (name, type, stored file, extracted text); voice replies generated with ElevenLabs; images generated with Google Gemini (stored per chat).
- Projects: apps users build: their files, versions, databases, secret values (stored in the app-hosting infrastructure), members, presence, visits to published sites (referrer host, kept 30 days).
- Reminders and schedules; money records (transactions, budgets, items); health: Hevy connection key (encrypted), workouts fetched live.
- Connections: Google (Gmail, Calendar, Drive, Docs, Sheets) and GitHub tokens (encrypted), users' own AI provider API keys (encrypted), MCP server addresses the user adds.
- Billing: payments (amount, method, invoice link, provider), subscriptions, coupons, referrals, waitlist; payer email goes to the payment gateway.
- Usage: model, provider, token counts and cost per request (no content); embedding usage.
- Workspaces and sharing: organisations, memberships, invites (email), shared chat links and view counts, reports of shared pages (reporter ID or a hash of their address).
- Feedback: likes/dislikes, reasons, note, and the chat only if the user ticks "include chat".
- Personalisation: personality, agent records, the souls and skills users give their crew members.
- Encryption: tokens, keys and secrets are encrypted (AES-256-GCM). Other content is stored without application-level encryption, in access-controlled systems.
- Chats and memory are NOT used to train AI models (already promised in the app).

## Processors / recipients (purpose → who → country)
- Generating replies and reading files/images/audio → AI model providers: Anthropic, OpenAI, Google (Gemini), OpenRouter, DeepSeek, and any OpenAI-compatible provider the admin or the user adds (users can bring their own keys) → mostly USA; DeepSeek China; others vary.
- Memory search (embeddings) → OpenAI, Google (Gemini) or Cohere → USA/Canada.
- Reading replies aloud → ElevenLabs → USA.
- Making images → Google (Gemini image models) → USA. Images carry Google's SynthID watermark.
- Web search when the AI searches → Tavily, Serper, Brave (or a self-hosted search) → USA.
- Email (sign-in codes, notices, invites) → SMTP provider [konfirmasi] → [negara]. Emails load Google Fonts.
- Payments → Xendit or DOKU → Indonesia.
- File storage → Biznet NEO Object Storage → Indonesia (West Java).
- App hosting, published apps' databases and secrets; code execution → our infrastructure (STEALTH: role + country only).
- Live updates → our own messaging server (self-hosted).
- Push notifications → Google Firebase Cloud Messaging (Android), Apple APNs (iOS), browsers' web-push services.
- Sign-in and connected services the user chooses → Google, GitHub, Hevy; MCP servers the user adds (the user's own choice).
- Transfers abroad happen for AI, embeddings, voice, images, search, Google, Firebase, Apple (UU PDP Art. 56).

## Cookies (first-party, functional only; no analytics, no ads, no tracking)
access_token & refresh_token (sign-in, httpOnly, up to 30 days), device_id (device, 2 years), device_registered (1 day), nm_theme (theme, 1 year), nm_last_sign_in (last sign-in method, 1 year), pending_sign_in (15 min), google_return_to (10 min), nm_github_back (short), language cookie (Paraglide). Browser storage (localStorage/sessionStorage) for chat drafts and unsent messages.

## Retention and rights (as they WILL work once the platform changes ship)
- Account deletion: from Settings › General (password or emailed code). The account closes at once; content is permanently erased after 30 days (signing back in within 30 days cancels). Kept after deletion: payment records (for tax/accounting law, [JANGKA WAKTU — konfirmasi, umumnya 10 tahun]), consent records, and usage records without content.
- Chat deletion: messages and the chat's files removed; unlinked files are erased within hours.
- Export: "Unduh data saya" (all chats, memory, files, money, projects, settings as a zip); memory alone as JSON; each project as zip or to GitHub.
- Sign-in tokens: 30 minutes (access), 30 days (refresh). Email codes 10 minutes; reset links 1 hour.
- Operational logs (agent events): [JANGKA WAKTU — keputusan, mis. 180 hari].
- Consent: recorded per document and version at sign-up; new material versions are accepted again in the app.
- Marketing email: opt-in (off by default for new accounts), unsubscribe link in every promotional email.

## Billing (facts)
- Plans: Free and paid plans [NAMA & HARGA PAKET — lihat halaman Paket]; prepaid months (billing terms) with discounts; coupons; referrals; a waitlist for plans not yet open.
- Payment via Xendit or DOKU hosted payment pages; the payment provider processes card/e-wallet/VA data — Nomi does not store card numbers.
- Refunds: there is no automated refund flow today. [KEPUTUSAN BISNIS: kebijakan pengembalian dana — misalnya pengembalian hanya untuk tagihan ganda/kesalahan sistem, dalam X hari].
- Allowance: plans include a monthly AI usage allowance (tokens); generated images and AI usage count against it.

## Content and publishing
- Users own their content and the apps they build; Nomi needs a licence to host, process and show it to provide the service.
- Shared chat links can be reported (existing report flow); published apps and shared pages can be taken down for illegal content (Permenkominfo 5/2020 obligations).
- AI output can be wrong; users are responsible for checking it and for the apps they publish.
