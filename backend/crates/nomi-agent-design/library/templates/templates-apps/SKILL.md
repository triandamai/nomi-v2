---
name: templates-apps
description: "Screen architecture patterns for SaaS dashboards, Indonesian POS registers, CRM, admin portals, and 390px consumer mobile apps."
license: "Written for Nomi"
source: "Nomi Design Library"
---
# App & Dashboard Templates

Choose the structural shell that matches the user's primary daily workflow:

| App Kind | Desktop Shell (`1440px`) | Mobile Shell (`390px`) | Key Craft Rule |
|---|---|---|---|
| **POS / Kasir** | Left scrollable catalog (tabs + 3-col photo cards) + fixed right `380px` order rail with big mono total + single Pay CTA | Top category pills + vertical item list + sticky bottom cart bar (`48px+` CTA) | Keep 95% neutral; neutral-ink active tab; 1 accent CTA only |
| **SaaS / Analytics Dashboard** | Fixed `232px` sidebar + main canvas (`3-4` KPI tiles in 1 row, primary chart, hairline table) | Top title + 2x2 KPI grid + stacked list cards | Use `IBM Plex Mono` for KPIs; zero nested card borders |
| **Consumer Mobile App** | Optional companion web view | Hero balance/status card + hairline list rows (`60px` tall) + single bottom CTA | Min `16px` body, `20px` outer margin, `>= 44px` tap targets |
| **Booking / Clinic Flow** | 2-column split (service/doctor selection left, live booking summary right) | Stepped vertical flow with transparent Rupiah price & sticky Confirm | Show exact prices (`Rp 350.000`) and real slots (`10.00 WIB`) |

Read `pen-format` references (`app-pos-light`, `app-saas-dark`, `app-mobile-consumer`) for ready-to-adapt JSON structures.

## Out of scope
Marketing websites live in `templates-web`; printable invoices/proposals live in `templates-documents`.
