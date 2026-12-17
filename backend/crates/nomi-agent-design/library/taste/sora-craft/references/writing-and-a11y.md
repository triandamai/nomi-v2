# Interface Writing & Accessibility Floor (DS v4 Craft)

Distilled from Nomi's `better-writing`, `better-accessibility`, and `nomi-interface-craft` skills for `.pen`, decks, and web interfaces.

## 1. Interface Copy Discipline
- **Voice is the product's, not an agency's:** Match the real business and user register (plain Bahasa Indonesia or plain English). Plain concrete words always beat clever slogans.
- **One vocabulary, one capitalization policy:** Pick one term per concept (`Saldo`, `Transaksi`, `Kirim`) and sentence case across headings, tabs, and buttons — never mix Title Case and sentence case arbitrarily.
- **Verb-first buttons & specific links:** Buttons name the action (`Top Up`, `Bayar QRIS`, `Simpan Perubahan`, `Kirim Uang`) rather than vague `OK` or `Submit`. Links name their destination (`Lihat semua transaksi`, `Atur limit harian`) instead of `Klik di sini`.
- **Settings describe the ON state:** Write toggle labels positively (`Notifikasi transaksi masuk`, `Konfirmasi PIN sebelum bayar`) so on/off meaning is never ambiguous.
- **Errors say how to fix, right next to where it broke:** Pair every error with a plain-language recovery step (`Saldo kurang Rp 45.000 — Top Up dulu atau pilih kartu lain`) directly adjacent to the affected input or panel.
- **Undo beats modal nagging:** Prefer reversible actions with a toast undo (`Dibatalkan · Urungkan`) for routine edits; reserve confirmation dialogs strictly for high-impact or irreversible transfers/deletions.
- **Empty states guide the first action:** State plainly what will live here and provide one primary button to create or populate it.

## 2. Accessibility Floor (Non-Negotiable)
- **Minimum hit areas:** Every interactive mobile tap target (icon buttons, quick actions, nav tabs, dismiss `x`) MUST be at least `44x44px` (`>= 32px` compact desktop controls), with `>= 8px` spacing between adjacent targets.
- **Visible labels above inputs:** Always place a clear persistent label above every form field; placeholders show format examples only (`cth. 0812-3456-7890`), never replacing the label.
- **Mobile inputs >= 16px:** Set mobile form field text to `>= 16px` so mobile browsers never auto-zoom on focus.
- **Never color alone:** Always pair status color (green/amber/red) with a second cue — an icon, sign (`+` / `-`), or short status word (`Berhasil`, `Tertunda`, `Gagal`).
- **Visible focus & keyboard cues:** Include clear focus-ring states (`2px` accent outline + `2px` offset) in design system strips and handoff specs so Koda implements full keyboard navigation and focus trapping on dialogs/sheets.
- **Reduced motion means less motion, not broken UX:** Specify calm opacity/color fallbacks for `prefers-reduced-motion: reduce` (drop translate/scale/loops while preserving clear state transitions).
