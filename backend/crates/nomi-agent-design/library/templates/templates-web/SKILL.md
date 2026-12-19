---
name: templates-web
description: "Page architecture for editorial websites, SaaS landing pages, portfolios, pricing tables, booking pages, and D2C product detail pages (1440px + 390px) using Taste 2.6 >=8-section rhythm and operable-showcase slots."
license: "MIT / Written for Nomi (adapted from Taste Skill 2.6 and REA-Web)"
source: "Nomi Design Library (taste-skill 2.6, Atharvsinh-codez/REA-Web)"
---
# Web Page Templates

## Full-Page Rhythm (Taste 2.6 — Never Repeat Identical Card Rows)
1. **3-second public opening:** Make the subject, concrete offer, and next action clear immediately. Let one hero subject or typographic composition dominate, backed by plain language (at most one short paragraph—cut slogans and setup questions). Move prices with terms, captions, choices, and secondary controls below unless asked.
2. **Explain the offer on first scroll:** Use the band immediately below the hero to substantiate the promise with a working example, live metric strip, or primary product evidence.
3. **One new question with evidence per section:** Every band earns its slot by answering one distinct buyer question (what it is -> how it works -> proof/output -> who uses it -> pricing/terms -> objections/FAQ -> next step).
4. **Vary scale midway:** Shift visual scale intentionally around section 4–5 (e.g., move from a wide full-bleed product stage into a tight 2-column editorial comparison, asymmetric split, or narrow `52ch` story block) so the page never reads as stacked card grids.
5. **At least 8 distinct sections on full sites (unless scoped smaller):** Count each interactive showcase or gallery once; exclude navigation, horizontal rules, footnotes, dialogs, and footer from the count.
6. **Operable-showcase slots:** Wherever a page includes feature tabs, code switchers, monthly/yearly pricing toggles, testimonial carousels, before/after sliders, or FAQ accordions, model them as **operable showcase slots** (with explicit default + alternate states in notes) for `components-handoff` (`interactive-showcases`)—never static fake-tab pictures.

## Proven Archetypes
1. **Landing / SaaS Page (`>= 8` sections):**
   - Clean 4-link nav (`~16px`, brand outside menu) -> 3-second Product-Proof Hero (one clear outcome + `>= 48px` display + bespoke visual; keep prices/terms below) -> First-Scroll Offer & Live Demo (pair working demo, labels, and chart together) -> **Operable Feature Switcher** (real tabs slot + visual preview) -> Midway Scale Shift (asymmetric deep-dive or 2-column workflow) -> Grounded Outcomes / Proof (carousel or hairline list, never fake stats) -> Pricing Table with billing/tax terms right where people choose (highlight 1 recommended tier; optional operable monthly/yearly `role="switch"` slot) -> FAQ Accordion slot (`<details>` / disclosure) + Focused Final CTA & Compact Footer.
2. **Editorial Brand / F&B / Hospitality Site (`>= 8` sections):**
   - Minimal wordmark nav -> Full-Bleed or Asymmetric Split Hero (daylight `_images/` photography; serif `Fraunces` only if supplied by brand identity or requested, else `Plus Jakarta Sans`) -> Origin / Story Block (narrow `52ch` column) -> **Operable Gallery / Seasonal Spotlight** -> Signature Menu / Offerings Hairline List (with Rupiah prices & terms) -> Space & Atmosphere Scale Shift -> Guest/Press Notes (real or clearly marked sample) -> Location, Hours & Reservation Block + Compact Footer.
3. **Portfolio / Studio Site:**
   - Wordmark + direct contact link -> Role & Selected Work Opening -> Project 1 (wide visual proof + role/outcome) -> Project 2 (vary camera distance & scale midway) -> Browse Visually or by Name Project Index -> Capabilities & Credits Hairline List -> Direct Contact CTA.
4. **E-Commerce Product Detail Page (PDP):**
   - Breadcrumb -> 55/45 split (operable product gallery/carousel left; product name, `tabular-nums` `IBM Plex Mono` price `Rp 1.850.000` with terms, operable zero-CLS variant swatches, single primary Buy CTA, compact material specs right) -> Scale-Shift Material/Craft Proof -> Grounded Buyer Reviews -> Related Products.

## Finish & MUST
- Answer **what it is, who it is for, and what it costs** above the fold or in the first two scrolls.
- Show both `1440px` desktop and `390px` mobile frames when designing a customer-facing site.
- Skip decorative rules, invented marks, routine arrows, repeated giant brand names, accent italics, `01/02` step numbers, generic eyebrow pills, uppercase mono labels, identical card trios, purple/neon presets, unrequested serifs, and glowing badges. Keep alt text on meaningful imagery.
- Read `pen-format` reference `web-editorial-landing` for a concrete `.pen` exemplar, and `components-handoff` (`interactive-showcases`) before handing operable sections to Koda.

## Out of scope
Operational apps, dashboards, and POS screens live in `sora-craft` (Operate mode) and `pen-format` gold exemplars (no 8-section quota on dashboards—start inside the task).
