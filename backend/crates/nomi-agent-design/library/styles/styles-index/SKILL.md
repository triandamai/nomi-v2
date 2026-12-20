---
name: styles-index
description: "Curated menu of eight 2026 visual direction archetypes with concrete hex palettes, font pairings, and surface recipes for proposing 2-4 genuinely distinct directions."
license: "Written for Nomi"
source: "Nomi Design Library"
---
# Styles Index: Eight 2026 Visual Directions

Read this alongside `sora-craft` before calling `propose_directions`. Offer **2 to 4 genuinely distinct directions** (differing in ground tone, typography mood, and layout structure, not just accent swaps) and mark one as recommended.

## Step 1: Browse Local Taste Library First
Before proposing directions, run `read_design_skill(topic: "search:<vertical mood>")` (e.g. `search:fintech dark`, `search:pos commerce`, `search:wellness paper`, `search:hospitality coral`) to pull **1–2 measured Taste Cards** from Nomi's 149-card Local Taste Library (`taste-references`). Use their measured hex tokens, font ratios, corner radii, and Do/Avoid rules to anchor your directions rather than inventing generic defaults.

Every direction below works with linear gradients, crisp shadows, reusable components, and bespoke `_images/...` photography generated via `generate_image`.

## Direction Menu

| Direction | Best For | Ground / Surface | Accent | Typography | Visual Signature |
|---|---|---|---|---|---|
| **1. Warm Editorial** | Cafés, roasteries, F&B, boutique brands, hospitality | `#FAF7F2` / `#FFFFFF` / `#F3EDE3` | `#8A2A1C` (terracotta) or `#9E471E` | `Plus Jakarta Sans` (serif `Fraunces` only if supplied/requested) | Large display scale, warm daylight photography, generous breathing room, hairline dividers |
| **2. Crisp Neutral SaaS** | POS, B2B dashboards, HR, billing, admin apps | `#FFFFFF` / `#F8F9FA` / `#F4F4F5` | `#18181B` or `#1D4ED8` | `Plus Jakarta Sans` + `IBM Plex Mono` | 95% neutral surfaces, single accent CTA, hairline rows, tabular KPIs |
| **3. Obsidian Operational Dark** | Devtools, cloud infra, analytics, AI builders | `#09090B` / `#141416` / `#1C1C20` | `#FAFAFA` or `#34D399` | `Space Grotesk` + `Inter` + `IBM Plex Mono` | True neutral darks, subtle 1px `#FFFFFF14` hairlines, zero neon glow |
| **4. Swiss Architectural Grid** | Studios, agencies, portfolios, events, culture | `#FFFFFF` / `#F4F4F5` | `#C81E1E` (Swiss red) or `#09090B` | `Space Grotesk` or `Inter` | Tight oversized headlines, visible 12-column discipline, 0-2px radii, hairline rows (no `01/02` numbering) |
| **5. Soft Tactile Consumer** | Mobile fintech, split-bill, booking, clinics, daily apps | `#F9F9FB` / `#FFFFFF` / `#F1F2F6` | `#0F766E` (deep teal) or `#2563EB` | `Plus Jakarta Sans` + `IBM Plex Mono` | Friendly `14-18px` radii, soft elevation, clear 48px mobile tap rows, calm trust |
| **6. Warm Paper Craft** | Artisan goods, leather, ceramics, wellness, local D2C | `#F6F3EC` / `#FBF9F4` / `#EDE8DD` | `#9A3412` (burnt sienna) or `#2F5D46` | `Instrument Sans` (serif `Fraunces` only if supplied/requested) | Tactile parchment ground, product-hero photography, restrained specs |
| **7. Product-Proof Split** | SaaS landing pages, waitlists, tools for builders | `#FFFFFF` / `#F4F4F5` (or `#09090B` dark) | `#09090B` or `#EA580C` | `Plus Jakarta Sans` + `IBM Plex Mono` | Friction-led headline paired directly with an honest real product UI showcase |
| **8. Bold Studio Poster** | Launches, campaigns, music/events, Gen-Z retail | `#F4EFE6` / `#FFFFFF` | `#D9480F` (signal orange) | `Space Grotesk` + `Plus Jakarta Sans` | Confident display scale, crisp high-contrast color blocks, optional subtle scrims over photos |

## MUST (When Calling `propose_directions`)
- Give each direction a memorable name, clear trade-off, exact hex palette (background, surface, ink, muted, accent; verified `>= 4.5:1` body contrast), exact Google Font pairing (serif only when supplied by the brand identity or requested), and layout thesis (3-second opening for Persuade, task-first for Operate).
- Skip Taste 2.6 bans across every direction: no `01/02` numbering, eyebrows/kickers, uppercase mono labels, routine arrows, card trios, decorative badges, purple/neon presets, or glow.
- Tailor directions to the user's actual brief and audience; never offer an Obsidian Dark theme for a sunlit family bakery unless asked.
- If the user supplied references (site, Instagram, logo), read `brand-extract` first and anchor at least one direction directly to their existing brand tokens.

## Out of scope
Full `.pen` token blocks live in `starter-systems`; slide deck themes live in `decks-html-ppt`.
