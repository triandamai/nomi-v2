(() => {
    const BOX_EDGE = 4;
    const SCREEN_EDGE = 8;
    const BIG_BOX = { width: 120, height: 60 };
    const TWO_ROWS = 88;
    const MOST_TEXTS = 1500;
    const MOST_NAMED = 3;
    const LETTERS_LEFT = 3;
    const SHORTEST_NAME = 5;
    const LONGEST_LABEL = 24;
    const LONGEST_NAME = 40;
    const ROOM_BESIDE_A_BUTTON = 8;
    const TALLEST_TAG = 40;
    const TALLEST_BUTTON = 64;
    const SMALLEST_PICTURE = 60;
    const READS_AS_TWO_BUTTONS = 24;
    const WIDEST_PHONE = 640;
    const READABLE = 4.5;
    const READABLE_WHEN_LARGE = 3;
    const LARGE = 24;
    const TALL_LETTERS = 40;
    const LARGE_WHEN_BOLD = 18.66;
    const BOLD = 700;
    const LETTERS_OR_NUMBERS = /[\p{L}\p{N}]/u;
    const PRICES = /(?:Rp|IDR|[$€£])\s?\d[\d.,]*/g;
    const MOST_OF_THE_SCREEN = 0.6;
    const TOP_OF_THE_SCREEN = 0.3;
    const COMES_AND_GOES = '[role=status], [role=alert], [role=dialog], [role=alertdialog], [role=menu], [role=listbox], [aria-live], [popover], dialog, vite-error-overlay';
    const FIELDS = 'input:not([type=hidden]), textarea, select';
    const NOT_READ = 'script, style, noscript, template, option, svg, [aria-hidden="true"], [inert]';
    const EVERYWHERE = { left: -Infinity, top: -Infinity, right: Infinity, bottom: Infinity };

    const room = document.documentElement.clientWidth;
    const remembered = (work) => {
        const known = new Map();
        return (el) => {
            if (!known.has(el)) known.set(el, work(el));
            return known.get(el);
        };
    };
    const css = remembered((el) => getComputedStyle(el));
    const place = remembered((el) => el.getBoundingClientRect());
    const shown = remembered((el) => el.checkVisibility({ opacityProperty: true, visibilityProperty: true }) && !el.closest(NOT_READ));
    const cut = (a, b) => ({ left: Math.max(a.left, b.left), top: Math.max(a.top, b.top), right: Math.min(a.right, b.right), bottom: Math.min(a.bottom, b.bottom) });
    const window_on = remembered((el) => {
        if (!el || el === document.body || el === document.documentElement) return EVERYWHERE;
        const outside = css(el).position === 'fixed' ? EVERYWHERE : window_on(el.parentElement);
        return css(el).overflowX === 'visible' && css(el).overflowY === 'visible' ? outside : cut(place(el), outside);
    });

    const short = (text) => text.trim().replace(/\s+/g, ' ').slice(0, 40);
    const kind = (el) => {
        const classes = (el.getAttribute('class') || '').split(/\s+/).filter((word) => word && !word.startsWith('svelte-')).join(' ').slice(0, 90);
        return `${el.tagName.toLowerCase()}${classes ? ` class="${classes}"` : ''}`;
    };
    const named = (el) => `${kind(el)} "${short(el.innerText || el.placeholder || el.getAttribute('aria-label') || '')}"`;

    const clear = (colour) => colour === 'transparent' || /[,/]\s*0\)$/.test(colour);
    const ground = remembered((el) => {
        if (!el) return 'rgb(255, 255, 255)';
        const colour = css(el).backgroundColor;
        return clear(colour) ? ground(el.parentElement) : colour;
    });
    const casts = (shadow) => shadow !== 'none' && shadow.split(/,(?![^(]*\))/).some((part) => {
        const colour = part.match(/[a-z]+\([^)]*\)/);
        return !(colour && clear(colour[0])) && /[1-9]/.test(part.replace(/[a-z]+\([^)]*\)/, ''));
    });
    const drawn = remembered((el) => {
        const style = css(el);
        const filled = style.backgroundImage !== 'none' || (!clear(style.backgroundColor) && style.backgroundColor !== ground(el.parentElement));
        const all = filled || casts(style.boxShadow);
        const line = (side) => parseFloat(style[`border${side}Width`]) > 0 && !clear(style[`border${side}Color`]);
        return { left: all || line('Left'), right: all || line('Right') };
    });
    const floats = (el) => /absolute|fixed/.test(css(el).position);

    const texts = [];
    const broken_words = new Set();
    const broken_prices = new Set();
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    while (texts.length < MOST_TEXTS && walker.nextNode()) {
        const node = walker.currentNode;
        const el = node.parentElement;
        if (!node.data.trim() || !shown(el)) continue;
        const range = document.createRange();
        range.selectNodeContents(node);
        const rows = [...range.getClientRects()];
        const words = node.data.trim().split(/\s+/);
        const letters = words.join('').length;
        if (letters >= SHORTEST_NAME && rows.length > words.length && letters / rows.length <= LETTERS_LEFT) broken_words.add(`"${short(node.data)}"`);
        for (const price of node.data.trim().length > LONGEST_LABEL ? [] : node.data.matchAll(PRICES)) {
            range.setStart(node, price.index);
            range.setEnd(node, price.index + price[0].length);
            if (new Set([...range.getClientRects()].map((row) => Math.round(row.top))).size > 1) broken_prices.add(`"${short(price[0])}"`);
        }
        for (const whole of rows) {
            const seen = cut(whole, window_on(el));
            if (seen.right - seen.left > 2 && seen.bottom - seen.top > 2) texts.push({ el, whole, seen, letters: node.data.trim(), says: `"${short(node.data)}"` });
        }
    }
    const controls = [...document.querySelectorAll(`button, ${FIELDS}`)].filter((el) => shown(el) && place(el).width > 2 && place(el).height > 2 && (drawn(el).left || el.matches(FIELDS)));
    const controlled = controls.map((el) => ({ el, whole: place(el), seen: cut(place(el), window_on(el)), says: named(el) })).filter(({ seen }) => seen.right - seen.left > 2 && seen.bottom - seen.top > 2);

    const holder = (thing) => {
        const its_own = thing.el.matches(`button, ${FIELDS}`) && thing.whole === place(thing.el);
        let part = its_own ? thing.el : null;
        for (let at = its_own ? thing.el.parentElement : thing.el; at && at !== document.body && at !== document.documentElement; at = at.parentElement) {
            const sides = drawn(at);
            const { width, height } = place(at);
            if (sides.left || sides.right) {
                if (width >= BIG_BOX.width && height >= BIG_BOX.height && !at.matches(FIELDS)) return { box: at, sides, part };
                part = at;
            }
            if (floats(at)) return null;
        }
        return { box: null, sides: { left: true, right: true }, part };
    };
    const edges = new Map();
    for (const thing of [...texts, ...controlled]) {
        const held = holder(thing);
        if (!held) continue;
        const { box, sides, part } = held;
        const inner = part ? place(part) : thing.whole;
        const seen = part ? cut(inner, window_on(part)) : thing.seen;
        const around = box ? place(box) : { left: 0, right: room, top: -Infinity, bottom: Infinity };
        const screen = !box || (around.left <= 1 && around.right >= room - 1);
        const near = screen ? SCREEN_EDGE : BOX_EDGE;
        const line = (side) => (box ? parseFloat(css(box)[`border${side}Width`]) : 0);
        const from = { left: seen.left - around.left - line('Left'), right: around.right - line('Right') - seen.right };
        if (seen.top < around.top - 1 || seen.bottom > around.bottom + 1) continue;
        if (part && from.left < near && from.right < near) continue;
        const close = ['left', 'right'].some((side) => sides[side] && Math.abs(inner[side] - seen[side]) < 1 && from[side] > -2 && from[side] < near);
        const key = screen ? 'screen' : box;
        if (close && !edges.has(key)) edges.set(key, screen ? `the screen: ${named(thing.el)}` : named(box));
    }

    const layer = remembered((el) => (!el ? null : floats(el) || css(el).position === 'sticky' ? el : layer(el.parentElement)));
    const ruler = document.createElement('canvas').getContext('2d');
    const inked = (line) => {
        if (!line.letters || parseFloat(css(line.el).fontSize) < TALL_LETTERS) return line;
        const { fontStyle, fontWeight, fontSize, fontFamily, textTransform } = css(line.el);
        ruler.font = `${fontStyle} ${fontWeight} ${fontSize} ${fontFamily}`;
        const written = ruler.measureText(textTransform === 'uppercase' ? line.letters.toUpperCase() : line.letters);
        const top = line.whole.top + written.fontBoundingBoxAscent - written.actualBoundingBoxAscent;
        const bottom = line.whole.bottom - written.fontBoundingBoxDescent + written.actualBoundingBoxDescent;
        return { ...line, seen: cut(line.seen, { ...EVERYWHERE, top, bottom }) };
    };
    const overlaps = new Set();
    const lines = [...texts.map(inked), ...controlled].sort((a, b) => a.seen.top - b.seen.top);
    for (let i = 0; i < lines.length && overlaps.size < MOST_NAMED; i++) {
        for (let j = i + 1; j < lines.length && lines[j].seen.top < lines[i].seen.bottom; j++) {
            const [a, b] = [lines[i], lines[j]];
            if (a.el.contains(b.el) || b.el.contains(a.el) || layer(a.el) !== layer(b.el)) continue;
            const both = cut(a.seen, b.seen);
            const lower = Math.min(a.seen.bottom - a.seen.top, b.seen.bottom - b.seen.top);
            if (both.right - both.left > 4 && both.bottom - both.top > lower / 2) overlaps.add(`${a.says} and ${b.says}`);
        }
    }

    const apart = (a, b) => ({ across: Math.max(a.left, b.left) - Math.min(a.right, b.right), down: Math.max(a.top, b.top) - Math.min(a.bottom, b.bottom) });
    const seen_part = (el) => cut(place(el), window_on(el));
    const pressed = [...document.querySelectorAll('button, a[href]')].filter((el) => shown(el) && drawn(el).left && drawn(el).right && place(el).height <= TALLEST_BUTTON);
    const tags = [...document.body.querySelectorAll('*')].filter((el) => {
        if (!shown(el) || el.matches(`button, a, ${FIELDS}`) || !drawn(el).left || !drawn(el).right || place(el).height > TALLEST_TAG) return false;
        return LETTERS_OR_NUMBERS.test(el.innerText || '') && !el.querySelector(`button, a[href], ${FIELDS}`);
    });
    const pictures = [...document.querySelectorAll('img, video')].filter((el) => shown(el) && place(el).width >= SMALLEST_PICTURE && place(el).height >= SMALLEST_PICTURE);
    const beside = pressed.flatMap((button) => [...tags, ...pictures].filter((el) => !button.contains(el) && !el.contains(button) && layer(el) === layer(button)).map((el) => ({ button, el, gap: apart(seen_part(button), seen_part(el)) })));
    const joined = (a, b) => Math.abs(a.left - b.left) <= 1 && Math.abs(a.right - b.right) <= 1;
    const what = (el) => (el.matches('img, video') ? `the picture "${short(el.getAttribute('alt') || '')}"` : named(el));
    const on_one_row = ({ button, el, gap }) => tags.includes(el) && gap.across > -1 && -gap.down > Math.min(place(el).height, place(button).height) / 2;
    const too_close = new Set(beside.filter((pair) => !on_one_row(pair)).filter(({ button, el, gap }) => {
        const between = Math.max(gap.across, gap.down);
        const next_to = Math.min(gap.across, gap.down) < 0 && between > -1 && between < ROOM_BESIDE_A_BUTTON - 0.5;
        return next_to && !(between < 1 && joined(seen_part(button), seen_part(el)));
    }).map(({ button, el, gap }) => `${named(button)} is ${Math.max(0, Math.round(Math.max(gap.across, gap.down)))}px from ${what(el)}`));
    const beside_button = new Set(beside.filter((pair) => on_one_row(pair) && pair.gap.across < READS_AS_TWO_BUTTONS).map(({ button, el }) => `${named(el)} beside ${named(button)}`));

    const squeezed = [...document.body.querySelectorAll('*')].filter((el) => {
        if (!/auto|scroll/.test(css(el).overflowY) || el.matches(FIELDS) || !shown(el)) return false;
        return el.clientHeight >= 8 && el.clientHeight < TWO_ROWS && el.scrollHeight > el.clientHeight * 1.5;
    });

    const scrolls = (el) => /auto|scroll/.test(css(el).overflowY) && el.scrollHeight > el.clientHeight;
    const bar = remembered((el) => {
        if (!el || el === document.body || el === document.documentElement || scrolls(el)) return null;
        return /fixed|sticky/.test(css(el).position) ? el : bar(el.parentElement);
    });
    const fills = (el) => place(el).width >= innerWidth * MOST_OF_THE_SCREEN && place(el).height >= innerHeight * MOST_OF_THE_SCREEN;
    const lid = (el) => {
        const { left, top, width, height } = place(el);
        const over = document.elementFromPoint(left + width / 2, top + height / 2);
        if (!over || el.contains(over) || over.contains(el) || over.closest('label')?.control === el || over.closest(COMES_AND_GOES)) return null;
        const it = layer(over);
        return it && !it.contains(el) && !fills(it) ? it : null;
    };
    const covered = [...document.querySelectorAll(`button, a[href], ${FIELDS}`)].filter((el) => shown(el) && bar(el)).map((el) => ({ el, by: lid(el) })).filter(({ by }) => by);

    const in_a_list = (el, panel) => el !== panel && (scrolls(el) || in_a_list(el.parentElement, panel));
    const off_the_bottom = scrollY > 0 ? [] : [...document.body.querySelectorAll('*')].filter((el) => /fixed|sticky/.test(css(el).position) && shown(el)).flatMap((panel) => {
        const { top, height } = place(panel);
        if (top <= 0 || top > innerHeight * TOP_OF_THE_SCREEN || height < innerHeight * MOST_OF_THE_SCREEN) return [];
        const button = [...panel.querySelectorAll('button')].find((el) => shown(el) && place(el).bottom > innerHeight && !in_a_list(el, panel));
        return button ? [`${kind(panel)} with the button "${short(button.innerText.replace(PRICES, ''))}"`] : [];
    });

    const cut_off = (el) => {
        const { textOverflow, overflowX, webkitLineClamp } = css(el);
        const on_one_line = textOverflow === 'ellipsis' && overflowX !== 'visible' && el.scrollWidth > el.clientWidth + 1;
        return on_one_line || (webkitLineClamp !== 'none' && overflowX !== 'visible' && el.scrollHeight > el.clientHeight + 1);
    };
    const is_a_name = (text) => text.length <= LONGEST_NAME && text.includes(' ');
    const cut_names = new Set([...document.body.querySelectorAll('*')].filter((el) => !el.matches(FIELDS) && shown(el) && cut_off(el)).map((el) => el.innerText.trim().replace(/\s+/g, ' ')).filter(is_a_name).map((name) => `"${name}"`));

    const without_words = innerWidth > WIDEST_PHONE ? [] : [...document.querySelectorAll('nav')].filter((el) => {
        if (!shown(el) || el.closest('footer')) return false;
        const wordless = [...el.querySelectorAll('a[href]')].filter((link) => shown(link) && !link.innerText.trim());
        return new Set(wordless.map((link) => link.pathname)).size > 1;
    });

    const pen = Object.assign(document.createElement('canvas'), { width: 1, height: 1 }).getContext('2d', { willReadFrequently: true });
    const rgba_of = remembered((colour) => {
        pen.clearRect(0, 0, 1, 1);
        pen.fillStyle = colour;
        pen.fillRect(0, 0, 1, 1);
        const [r, g, b, a] = pen.getImageData(0, 0, 1, 1).data;
        return { rgb: [r, g, b], alpha: a / 255 };
    });
    const linear = (rgb) => rgb.map((part) => part / 255).map((part) => (part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4));
    const light = (rgb) => {
        const [r, g, b] = linear(rgb);
        return 0.2126 * r + 0.7152 * g + 0.0722 * b;
    };
    const contrast = (one, other) => {
        const [dark, bright] = [light(one), light(other)].sort((a, b) => a - b);
        return (bright + 0.05) / (dark + 0.05);
    };
    const laid_on = ({ rgb, alpha }, under) => rgb.map((part, at) => part * alpha + under[at] * (1 - alpha));

    const share_seen = remembered((el) => (el ? Number(css(el).opacity) * share_seen(el.parentElement) : 1));
    const moving = document.getAnimations().map(({ effect }) => effect?.target).filter(Boolean);
    const still_appears = (el) => share_seen(el) < 1 && moving.some((target) => target.contains(el));
    const opened_at = scrollY;
    const colour_behind = (el, { left, right, top, bottom }) => {
        const middle = (top + bottom) / 2 + opened_at;
        if (middle < scrollY || middle >= scrollY + innerHeight) scrollTo({ top: middle - innerHeight / 2, behavior: 'instant' });
        const stack = document.elementsFromPoint((left + right) / 2, middle - scrollY);
        if (!stack.includes(el)) return null;
        const layers = [];
        for (const at of stack.slice(stack.indexOf(el))) {
            if (at.matches('img, video, canvas, svg, svg *') || css(at).backgroundImage !== 'none') return null;
            const layer = rgba_of(css(at).backgroundColor);
            if (layer.alpha > 0 && share_seen(at) < 1) return null;
            layers.push(layer);
            if (layers.at(-1).alpha === 1) break;
        }
        return layers.reduceRight((under, layer) => laid_on(layer, under), [255, 255, 255]);
    };
    const weak_text = new Map();
    for (const { el, seen, says } of texts.toSorted((a, b) => a.seen.top - b.seen.top)) {
        if (!LETTERS_OR_NUMBERS.test(says) || el.closest(':disabled, [aria-disabled="true"]') || still_appears(el)) continue;
        const under = colour_behind(el, seen);
        if (!under) continue;
        const size = parseFloat(css(el).fontSize);
        const large = size >= LARGE || (size >= LARGE_WHEN_BOLD && Number(css(el).fontWeight) >= BOLD);
        const { rgb, alpha } = rgba_of(css(el).color);
        const reads = contrast(laid_on({ rgb, alpha: alpha * share_seen(el) }, under), under);
        if (reads < (large ? READABLE_WHEN_LARGE : READABLE)) weak_text.set(says, `${says} ${reads.toFixed(1)}:1`);
    }
    scrollTo({ top: opened_at, behavior: 'instant' });

    const leads_to = (el) => [...el.querySelectorAll('a[href]')].map((link) => link.href).join(' ');
    const bars = [...document.querySelectorAll('header, nav')].filter((el) => shown(el) && !el.closest('footer') && el.querySelectorAll('a[href]').length > 1);
    const again = bars.filter((el, at) => bars.slice(0, at).some((other) => other.tagName === el.tagName && !other.contains(el) && leads_to(other) === leads_to(el)));
    const twice = again.filter((el) => !again.some((other) => other !== el && other.contains(el)));

    return {
        covered: covered.slice(0, MOST_NAMED).map(({ el, by }) => `${named(el)} under ${named(by)}`),
        twice: twice.slice(0, MOST_NAMED).map(named),
        broken_words: [...broken_words].slice(0, MOST_NAMED),
        broken_prices: [...broken_prices].slice(0, MOST_NAMED),
        on_the_edge: [...edges.values()].slice(0, MOST_NAMED),
        on_each_other: [...overlaps].slice(0, MOST_NAMED),
        off_the_bottom: off_the_bottom.slice(0, MOST_NAMED),
        cut_names: [...cut_names].slice(0, MOST_NAMED),
        without_words: without_words.slice(0, MOST_NAMED).map(named),
        weak_text: [...weak_text.values()].slice(0, MOST_NAMED),
        too_close: [...too_close].slice(0, MOST_NAMED),
        beside_button: [...beside_button].slice(0, MOST_NAMED),
        squeezed: squeezed.slice(0, MOST_NAMED).map((el) => `${named(el)}, ${el.clientHeight}px high`),
    };
})()
