(async () => {
    const MOST_PRESSES = 5;
    const ANSWERS_WITHIN = 2500;
    const LOOK_AGAIN = 100;
    const TAKES_IN = 150;
    const USUAL_AMOUNT = 100000;
    const PAYS = /\b(bayar|pembayaran|pay|checkout|beli|buy|pesan|order|booking|book|reservasi|reserve|daftar)\b/i;
    const GOES_ON = /\b(lanjut\w*|continue|next|proses|process|selesai\w*|konfirmasi|confirm|complete|simpan|save|kirim|send|submit)\b/i;
    const TURNS_BACK = /\b(hapus|delete|remove|buang|kosongkan|clear|batal\w*|cancel|tutup|close|kembali|back|keluar|log ?out|sign ?out|riwayat|history)\b/i;
    const ONLY_KEEPS_A_COPY = /\b(unduh|download|cetak|print)\b/i;
    const EXACT_AMOUNT = /\b(uang pas|exact)\b/i;
    const A_CHOICE = /^(role|aria-(pressed|checked|selected))$/;

    const did = window.__did;
    const wait = (ms) => new Promise((done) => setTimeout(done, ms));
    const shown = (el) => el.checkVisibility({ opacityProperty: true, visibilityProperty: true }) && el.getBoundingClientRect().width > 0;
    const label = (el) => (el.innerText || el.getAttribute('aria-label') || '').trim().replace(/\s+/g, ' ');
    const dialog = () => [...document.querySelectorAll(did.dialogs)].filter(shown).at(-1);
    const without_the_time = (text) => text.replace(/\b\d{1,2}[.:]\d{2}[.:]\d{2}\b|\b\d{1,2}:\d{2}\b/g, '');

    const pressed = new Set();
    const buttons_in = (part) => [...part.querySelectorAll('button')].filter((el) => shown(el) && !el.disabled && !pressed.has(el) && !el.closest('nav') && ![...el.attributes].some(({ name }) => A_CHOICE.test(name)));
    const next_button = (part, in_a_dialog) => {
        const buttons = buttons_in(part).filter((el) => !TURNS_BACK.test(label(el)) && (!ONLY_KEEPS_A_COPY.test(label(el)) || GOES_ON.test(label(el))));
        const sends = in_a_dialog && buttons.filter((el) => el.form && el.type === 'submit').at(-1);
        return sends || buttons.filter((el) => PAYS.test(label(el))).at(-1) || (in_a_dialog && buttons.filter((el) => GOES_ON.test(label(el))).at(-1)) || null;
    };

    const type_in = (el, value) => {
        Object.getOwnPropertyDescriptor(Object.getPrototypeOf(el), 'value').set.call(el, value);
        for (const kind of ['input', 'change']) el.dispatchEvent(new Event(kind, { bubbles: true }));
    };
    const answer_for = (el, amount) => {
        const about = `${el.type} ${el.inputMode} ${el.autocomplete} ${el.name} ${el.id}`.toLowerCase();
        if (/\btel\b|telp|telepon|phone|whatsapp|no_?hp/.test(about)) return '081234567890';
        if (/email/.test(about)) return 'budi@example.com';
        if (/number|numeric|decimal/.test(about)) return String(Math.min(amount, Number(el.max) || amount));
        if (el.type === 'date') return el.min || new Date(Date.now() + 86400000).toISOString().slice(0, 10);
        if (el.type === 'time') return el.min || '10:00';
        return el.required ? 'Budi Santoso' : '';
    };
    const fill_in = async (part) => {
        const amounts = (part.innerText.match(/\d{1,3}(?:[.,]\d{3})+|\d+/g) || []).map((said) => Number(said.replace(/[.,]/g, '')));
        const amount = Math.max(0, ...amounts) || USUAL_AMOUNT;
        const empty = (el) => shown(el) && !el.disabled && !el.readOnly && (!el.value || el.value === '0');
        for (const el of [...part.querySelectorAll('input:not([type=hidden], [type=search], [type=checkbox], [type=radio], [type=file]), textarea')].filter(empty)) {
            const answer = answer_for(el, amount);
            if (answer) type_in(el, answer);
        }
        for (const el of [...part.querySelectorAll('select[required]')].filter(empty)) {
            const first = [...el.options].find((option) => option.value && !option.disabled);
            if (first) type_in(el, first.value);
        }
        await wait(TAKES_IN);
        const exact = buttons_in(part).find((el) => EXACT_AMOUNT.test(label(el)));
        if (exact) exact.click();
        await wait(TAKES_IN);
    };

    const held = () => [...document.querySelectorAll('input, textarea, select')].map((el) => `${el.value} ${el.checked} ${el === document.activeElement}`);
    const now = (button) => [without_the_time(document.body.innerText), held(), scrollY, location.pathname, document.querySelectorAll(did.dialogs).length, button.disabled, button.getAttribute('aria-busy'), did.count, (window.__heard || []).length].join('|');
    const answers = async (button) => {
        const before = now(button);
        button.click();
        for (let waited = 0; waited < ANSWERS_WITHIN; waited += LOOK_AGAIN) {
            await wait(LOOK_AGAIN);
            if (now(button) !== before) return true;
        }
        return false;
    };

    did.holding = true;
    const went_on = [];
    const [here, sent] = [location.pathname, did.count];
    while (went_on.length < MOST_PRESSES && location.pathname === here && did.count === sent) {
        const open = dialog();
        if (open) await fill_in(open);
        const button = next_button(open || document.body, Boolean(open));
        if (!button || (button.form && button.type === 'submit' && !button.form.noValidate && !button.form.checkValidity())) break;
        pressed.add(button);
        went_on.push(label(button).slice(0, 40));
        if (!(await answers(button))) return { went_on, stuck: true };
        await wait(TAKES_IN);
    }
    return { went_on, stuck: false };
})()
