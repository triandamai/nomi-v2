---
name: writing
audience: both
delivery: always
description: "Clear interface copy: verb-first buttons, actionable errors, forward-pointing empty states and consistent terminology."
license: MIT
source: Nomi
---

# Writing

Write interface copy in the user's language (natural Indonesian when the user writes in Indonesian, plain English when in English) so every label, error and empty state tells the person what happens next.

## Voice and consistency
- Pick one term per object and action and keep it everywhere (if it is `Pesanan` in the nav, do not switch to `Transaksi` in the button and `Order` in the toast).
- Use sentence case consistently across headings, labels and buttons. Skip marketing slogans, filler intros and exclamation marks in UI chrome.
- Match tone to stakes: brief and neutral for routine tools; calm and explicit (no humor, no "Oops!") for errors and destructive actions.

## Controls and links
- Start button labels with a concrete verb (`Simpan produk`, `Bayar tunai`, `Hapus pesanan`, never `OK`, `Ya`, `Lanjut!` or `Klik di sini`).
- Label toggles for their ON state (`Kirim struk WhatsApp`, never double negatives like `Jangan kirim struk`).
- Write link text that makes sense out of context (`Lihat laporan harian`, never `Selengkapnya`).
- Use placeholders for realistic format examples (`Contoh: Roti Sourdough 400g`), never as a substitute for a visible `<label>`.

## Errors, confirmations and empty states
- Errors sit beside the failing field, state the plain cause, and explain how to fix it (`Masukkan harga lebih dari Rp 0`, never raw HTTP codes or `Input tidak valid`).
- Prefer instant action + Undo (`Urungkan`) for frequent reversible actions (archive, remove item from cart).
- Confirm only irreversible or high-impact actions: title names the action + object (`Hapus 3 produk?`), body states what cannot be undone, buttons repeat the verb (`Hapus produk` / `Batal`, never `Ya` / `Tidak`).
- Empty states explain what belongs here and give one primary button to create the first item. Filtered empty states name the active filter/query and offer a one-click `Reset filter`.
