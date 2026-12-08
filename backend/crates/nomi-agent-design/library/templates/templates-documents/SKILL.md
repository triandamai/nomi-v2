---
name: templates-documents
description: "Layout patterns for Indonesian business documents on canvas: invoice, kuitansi, price list, proposal cover, and laporan keuangan."
license: "Written for Nomi"
source: "Nomi Design Library"
---
# Business Document Templates (Indonesian Context)

Draw printable A4 portrait frames (`794 x 1123` at 96 DPI or `1240 x 1754` high-res) with generous `64px` margins, `#FFFFFF` ground, crisp hairlines, and `IBM Plex Mono` right-aligned Rupiah columns.

## Document Archetypes
1. **Invoice / Tagihan:** Company wordmark + `INVOICE #INV-2026-041` top split -> Billed To (`PT Nusantara Rasa`, address) & Due Date (`26 Jul 2026`) -> Hairline line-item table (`Deskripsi`, `Qty`, `Harga`, `Subtotal`) -> Right-aligned Subtotal, PPN 11%, bold **Total** -> Bank transfer details (`BCA 5270-xxx-xxx a.n. ...`).
2. **Kuitansi (Receipt):** Compact horizontal or half-A4 frame with receipt number, received-from name, Rupiah amount in figures and words (`Terbilang`), purpose, date, and signature block.
3. **Price List / Daftar Harga:** Editorial header with brand story + clean 2-column hairline menu/service list with transparent Rupiah prices and optional 1-2 bespoke `_images/` photography accents.
4. **Laporan / Executive Summary:** Title + period -> 3-4 top KPI tiles -> Structured summary table -> Short bullet takeaways.

## MUST
- Keep 95%+ of the page clean white paper for legibility and printing.
- Right-align every currency column and use consistent Indonesian dot separators (`Rp 1.250.000`).

## Out of scope
Multi-slide presentations live in `decks-html-ppt`.
