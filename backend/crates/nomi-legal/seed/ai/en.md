---
title: "AI Transparency Statement"
summary: "How Nomi uses artificial intelligence: the models and providers involved, limits, human oversight, and how to report problems."
version: "1.0"
effective: "[TANGGAL BERLAKU]"
updated: "[TANGGAL PEMBARUAN]"
---

> This is an English translation. If it differs from the Indonesian version, **the Indonesian version prevails** (UU 24/2009).

## 1. What the AI does in Nomi

Nomi is an AI assistant that works as a "crew" of AI agents: Nomi (the main assistant), Rena (planner), Sora (designer), Koda (developer), and others. The crew chats with you, remembers relevant things, sets reminders, tracks money, connects to services you choose (Google, GitHub, Hevy), reads files, images and voice, makes images, reads replies aloud, searches the web, and builds and publishes web apps for you. You are interacting with an AI system, not a person.

## 2. Models and providers

Replies are produced by third-party **large language models**. For other functions we use embedding models (memory search), voice models and image models.

| Function | Provider |
|---|---|
| Replies; reading files/images/audio | Anthropic, OpenAI, Google (Gemini), OpenRouter, DeepSeek, and any other OpenAI-compatible provider added by the admin or by you |
| Memory search (embeddings) | OpenAI, Google (Gemini) or Cohere |
| Voice | ElevenLabs |
| Image generation | Google (Gemini image models) |
| Web search | Tavily, Serper, Brave (or a search service we host ourselves) |

**Choice of providers.** The Nomi admin may configure available providers, and you may use **your own API key**. If you use your own key or provider, your data is also subject to that provider's terms. Locations and transfer safeguards are in the [Sub-processor List](/legal/sub-pemroses) and the [Privacy Policy](/legal/privasi).

## 3. Limits: AI output can be wrong

AI output can be **incorrect, biased, incomplete or out of date**, and can sound confident while wrong. **You must check it** before relying on it, especially for legal, health, financial or safety matters, and before publishing AI-built apps or code. AI output is not professional advice. You remain responsible for the content and apps you publish, as set out in the [Terms of Service](/legal/ketentuan) and [Acceptable Use](/legal/penggunaan).

## 4. Human oversight and approvals

- The app **asks for your approval** before costly or outward-facing actions, for example making an image (it uses your usage allowance) or sending an email.
- You can view, correct, forget and export what the AI remembers about you.
- You can delete chats, disconnect services and delete your account at any time.
- Reports of harmful content are reviewed by people (see section 8).

## 5. AI-generated images

Images made through Nomi carry Google's **SynthID** watermark so they can be recognised as AI-made. Do not remove it or present AI images as genuine photographs in order to mislead.

## 6. Your data and model training

Your chats and memory are **not used to train AI models**. Message content is sent to model providers only to produce your reply. Usage records (model, provider, token counts, cost) are kept without content. Third-party providers' terms may govern handling on their side; see the [Sub-processor List](/legal/sub-pemroses). [CONFIRM: retention/training status on each provider's API account.]

## 7. Alignment with Menkominfo Circular No. 9 of 2023

We aim to apply the AI ethics values of that Circular:

| Value | How we apply it |
|---|---|
| Inclusivity | Interface in Indonesian and English; we work to reduce bias and accept reports |
| Humanity | AI assists people; important decisions stay with you |
| Safety | Tokens, keys and secrets are encrypted (AES-256-GCM); controlled access; approval before risky actions |
| Accessibility | Works on web, Android and iOS; we keep improving accessibility [CONFIRM claim] |
| Transparency | This statement, notice that you are talking to AI, SynthID, and the provider list |
| Credibility and accountability | Accuracy warnings, reporting channels, and an accountable contact |
| Personal data protection | UU PDP; no model training on chats and memory; rights to access, correct, delete and export |
| Sustainable development and environment | We limit unnecessary use through usage allowances and approval before costly actions |
| Intellectual property | You own your content; we respect copyright and accept infringement reports |

## 8. Reporting harmful output

If the AI produces content that is harmful, unlawful, discriminatory or misleading, report it with the like/dislike button in the app (choose a reason; include the chat only if you tick that option) or by email to **legal@nomi.build**. For shared or published content, follow [Content and Copyright Reporting](/legal/laporan).

## 9. Changes

We update this statement when providers, functions or practices change, and notify you in the app of material changes. See also [Operator Identity and Contact](/legal/penyelenggara).

---

**Operator:** PT Gak Kemahalan Gak Kemurahan, NIB 2906260084705, Jl. Satria II No. 148, Desa/Kelurahan Grogol, Kec. Grogol Petamburan, Kota Adm. Jakarta Barat, Provinsi DKI Jakarta, Kode Pos 11460, legal@nomi.build.
