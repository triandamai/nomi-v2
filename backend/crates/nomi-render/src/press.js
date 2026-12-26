(async () => {
    const TILE = { width: 96, height: 64 };
    const ENOUGH_ALIKE = 3;
    const PRESSES = 8;
    const BETWEEN_PRESSES = 500;
    const CHANGES_SOMETHING = /\b(hapus|delete|remove|buang|batal|cancel|bayar|pay|checkout|beli|buy|kirim|send|submit|simpan|save|keluar|log ?out|sign ?out|unduh|download|cetak|print)\b/i;

    const label = (el) => (el.innerText || el.getAttribute('aria-label') || '').trim().replace(/\s+/g, ' ');
    const big = (el) => { const box = el.getBoundingClientRect(); return box.width >= TILE.width && box.height >= TILE.height; };
    const looks_safe_to_press = (el) => !el.disabled && !(el.form && el.type === 'submit') && ![...el.attributes].some(({ name }) => /^(role|aria-(pressed|checked|selected))$/.test(name)) && label(el) && !CHANGES_SOMETHING.test(label(el));

    const hold_back_writes = () => {
        const reads = (method) => /^(get|head|options)$/i.test(method || 'GET');
        const ask = window.fetch;
        window.fetch = (what, how) => (reads(how?.method || what?.method) ? ask(what, how) : new Promise(() => {}));
        const open = XMLHttpRequest.prototype.open;
        const send = XMLHttpRequest.prototype.send;
        XMLHttpRequest.prototype.open = function (method, ...rest) { this.only_reads = reads(method); return open.call(this, method, ...rest); };
        XMLHttpRequest.prototype.send = function (...body) { return this.only_reads ? send.apply(this, body) : undefined; };
        navigator.sendBeacon = () => true;
    };

    const alike = new Map();
    for (const el of document.querySelectorAll('button')) {
        if (!el.checkVisibility({ opacityProperty: true, visibilityProperty: true }) || !big(el) || !looks_safe_to_press(el)) continue;
        const kind = el.className;
        alike.set(kind, [...(alike.get(kind) || []), el]);
    }
    const tiles = [...alike.values()].find((same) => same.length >= ENOUGH_ALIKE);
    if (!tiles) return null;

    hold_back_writes();
    const pressed = label(tiles[0]).slice(0, 40);
    const heard_before = (window.__heard || []).length;
    let changed = false;
    new MutationObserver(() => { changed = true; }).observe(document.body, { subtree: true, childList: true, characterData: true, attributes: true });
    for (let at = 0; at < PRESSES && !changed && (window.__heard || []).length === heard_before; at++) {
        tiles[0].click();
        await new Promise((done) => setTimeout(done, BETWEEN_PRESSES));
    }
    return changed || (window.__heard || []).length > heard_before ? pressed : null;
})()
