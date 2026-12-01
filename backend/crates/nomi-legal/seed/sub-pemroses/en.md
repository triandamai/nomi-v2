---
title: "Sub-processor List"
summary: "The parties that receive personal data on Nomi's behalf, their purpose, data categories, location and safeguards."
version: "1.0"
effective: "[TANGGAL BERLAKU]"
updated: "[TANGGAL PEMBARUAN]"
---

> This is an English translation. If it differs from the Indonesian version, **the Indonesian version prevails** (UU 24/2009).

## 1. About this list

To run the service we use third parties (sub-processors) that process personal data on our behalf. This list supplements the [Privacy Policy](/legal/privasi). Recipients shown by category rather than name are our own infrastructure.

## 2. Recipients

| Recipient | Purpose | Data categories | Location | Safeguard |
|---|---|---|---|---|
| Anthropic, OpenAI, Google (Gemini), OpenRouter, DeepSeek; and any OpenAI-compatible provider added by the admin or a user | Producing replies; reading files, images, audio | Message content, files, images, voice you send to a model | Mostly United States; DeepSeek: China; others vary | Cross-border transfer under UU PDP Art. 56; provider terms/processing agreements; only necessary data sent; content not used to train models [CONFIRM per provider] |
| OpenAI, Google (Gemini) or Cohere | Memory search (embeddings) | Memory text | United States/Canada | As above |
| ElevenLabs | Reading replies aloud | Reply text | United States | As above |
| Google (Gemini image models) | Making images | Image prompts and related context | United States | As above; images carry SynthID |
| Tavily, Serper, Brave (or a search service we host) | Web search when the AI searches | Search keywords | United States | As above; only keywords sent |
| Email (SMTP) provider [NAMA PENYEDIA EMAIL — confirm] | Sign-in codes, notices, invites | Email address, email content | [COUNTRY — confirm] | [CONFIRM] |
| Google Fonts (loaded in emails) | Displaying fonts in emails | IP address of the device opening the email | United States/global | Google's terms |
| Xendit or DOKU | Payments | Payer email, amount, method, status | Indonesia | Provider-hosted payment page; Nomi stores no card numbers |
| Biznet NEO Object Storage | File storage | Files you upload, generated images | Indonesia (West Java) | Access-controlled [CONFIRM storage encryption] |
| Our app-hosting infrastructure | Running Nomi and the apps you publish, their databases and secret values | Project content, app databases, secrets (encrypted AES-256-GCM) | [LOKASI SERVER HOSTING — confirm] | Infrastructure owned/managed by us; controlled access |
| Our code-execution environment | Running project code | Project files | [LOKASI SERVER HOSTING — confirm] | Isolated per project [CONFIRM] |
| Nomi's main database | Storing accounts, chats, memory and other data | All categories in the Privacy Policy | [LOKASI DATABASE — confirm] | Controlled access; tokens, keys and secrets encrypted |
| Our own messaging server | Live updates | Transient events and messages | Same as our infrastructure | Self-managed |
| Google Firebase Cloud Messaging; Apple (APNs); browser web-push services | Push notifications | Device token, short notification text | United States/global | Transfer under UU PDP Art. 56 |
| Google; GitHub; Hevy; MCP servers you add | Services you choose to connect (including Google sign-in) | Data you authorise | Varies | Your choice and authorisation; disconnect any time |

## 3. Transfers outside Indonesia

Data is sent abroad for AI, embeddings, voice, images, search, Google, Firebase and Apple. We do so with regard to UU PDP Art. 56 (destination country with equal or higher protection, or adequate and binding safeguards, or your consent). [DECISION: transfer basis per recipient, to be reviewed by counsel.]

## 4. How we tell you about changes

We update this page (see the updated date above) when a recipient is added or changes. For material changes we also notify you in the app or by email, and ask for consent again where required. You may ask questions or object at legal@nomi.build; see also the [AI Transparency Statement](/legal/ai), [Cookie Notice](/legal/cookie) and [Operator Identity and Contact](/legal/penyelenggara).

---

**Operator:** PT Gak Kemahalan Gak Kemurahan, NIB 2906260084705, Jl. Satria II No. 148, Desa/Kelurahan Grogol, Kec. Grogol Petamburan, Kota Adm. Jakarta Barat, Provinsi DKI Jakarta, Kode Pos 11460, legal@nomi.build.
