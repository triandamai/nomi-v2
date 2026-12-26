(async () => {
    const TILE = { width: 96, height: 64 };
    const ENOUGH_ALIKE = 3;
    const PRESSES = 8;
    const BETWEEN_PRESSES = 500;
    const CHOSEN = 3;
    const SETTLES = 200;
    const CHANGES_SOMETHING = /\b(hapus|delete|remove|buang|batal|cancel|bayar|pay|checkout|beli|buy|kirim|send|submit|simpan|save|keluar|log ?out|sign ?out|unduh|download|cetak|print)\b/i;

    const label = (el) => (el.innerText || el.getAttribute('aria-label') || '').trim().replace(/\s+/g, ' ');
    const big = (el) => { const box = el.getBoundingClientRect(); return box.width >= TILE.width && box.height >= TILE.height; };
    const looks_safe_to_press = (el) => !el.disabled && !(el.form && el.type === 'submit') && ![...el.attributes].some(({ name }) => /^(role|aria-(pressed|checked|selected))$/.test(name)) && label(el) && !CHANGES_SOMETHING.test(label(el));

    const alike = new Map();
    for (const el of document.querySelectorAll('button')) {
        if (!el.checkVisibility({ opacityProperty: true, visibilityProperty: true }) || !big(el) || !looks_safe_to_press(el)) continue;
        const kind = el.className;
        alike.set(kind, [...(alike.get(kind) || []), el]);
    }
    const tiles = [...alike.values()].find((same) => same.length >= ENOUGH_ALIKE);
    if (!tiles) return null;

    window.__did.holding = true;
    const pressed = label(tiles[0]).slice(0, 40);
    const heard_before = (window.__heard || []).length;
    let changed = false;
    new MutationObserver(() => { changed = true; }).observe(document.body, { subtree: true, childList: true, characterData: true, attributes: true });
    for (let at = 0; at < PRESSES && !changed && (window.__heard || []).length === heard_before; at++) {
        tiles[0].click();
        await new Promise((done) => setTimeout(done, BETWEEN_PRESSES));
    }
    if (!changed && (window.__heard || []).length === heard_before) return null;
    for (const tile of tiles.slice(1, CHOSEN)) {
        if (document.querySelector(window.__did.dialogs) || !tile.isConnected) break;
        tile.click();
        await new Promise((done) => setTimeout(done, SETTLES));
    }
    return pressed;
})()
