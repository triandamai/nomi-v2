// @ts-nocheck
(function () {
	if (window.parent === window || window.__nomiCanvas) return;
	window.__nomiCanvas = true;

	const READY_PARTS = /(^|\/)(components\/ui|node_modules)\//;
	const PROJECT_FOLDER = /^.*\/home\/(?:[^/]+\/)?project\//;
	const PREVIEW_BASE = /^\/projects\/[^/]+\/(?:sandbox\/)?preview\/~[^/]+/;
	const LINE = 'rgb(16 185 129)';
	const PHONE = '(max-width: 767.98px)';
	const TEXT_MAX = 500;
	const MODES = ['browse', 'select', 'edit', 'draw', 'comment'];
	const KINDS = {
		a: 'link', button: 'button', summary: 'button', h1: 'heading', h2: 'heading', h3: 'heading', h4: 'heading', h5: 'heading', h6: 'heading',
		p: 'text', span: 'text', strong: 'text', em: 'text', b: 'text', i: 'text', small: 'text', label: 'text', blockquote: 'text', code: 'text', pre: 'text', time: 'text',
		img: 'image', picture: 'image', video: 'video', svg: 'icon', input: 'field', textarea: 'field', select: 'field',
		ul: 'list', ol: 'list', li: 'item', nav: 'nav', header: 'header', footer: 'footer', form: 'form', table: 'table', tr: 'item', article: 'card',
	};
	const LOOKS = ['color', 'background-color', 'font-size', 'font-weight', 'text-align', 'border-radius', 'padding-top', 'padding-left', 'row-gap', 'border-top-width', 'display', 'flex-direction'];

	const base = (location.pathname.match(PREVIEW_BASE) || [''])[0];
	const keys = new WeakMap();
	const found = new Map();
	const places = new WeakMap();
	let lastKey = 0;
	let mode = 'browse';
	let words = {};
	let hovered = null;
	let picked = [];
	let peers = [];
	let typing = null;
	let undo = [];
	let pending = [];
	let mutedUntil = 0;
	let lastState = 0;
	let pointer = {};

	const post = (message) => window.parent.postMessage(message, '*');
	const page = () => (location.pathname.startsWith(base) ? location.pathname.slice(base.length) || '/' : location.pathname) + location.search + location.hash;
	const isElement = (node) => Boolean(node) && node.nodeType === Node.ELEMENT_NODE;
	const tagOf = (element) => element.tagName.toLowerCase();
	const tidy = (text) => (text || '').replace(/\s+/g, ' ').trim();
	const isOurs = (element) => Boolean(layer) && (element === layer.host || layer.host.contains(element));
	const isWhole = (element) => element === document.documentElement || element === document.body;
	const cleanPath = (file) => file.replace(PROJECT_FOLDER, '').replace(/^\.?\//, '');

	function tellState(force) {
		if (Date.now() < mutedUntil) return;
		post({ type: 'nomi:preview-state', scrollX: window.scrollX, scrollY: window.scrollY, path: page(), rx: pointer.rx, ry: pointer.ry, force: Boolean(force) });
	}

	function sveltePlace(element) {
		const meta = element.__svelte_meta;
		if (!meta || !meta.loc) return null;
		const spots = [{ path: meta.loc.file, line: meta.loc.line, column: meta.loc.column }];
		for (let up = meta.parent; up; up = up.parent) {
			if (up.type === 'component' && up.file) spots.push({ path: up.file, line: up.line, column: up.column, part: up.componentTag });
		}
		return spots;
	}

	function fiberOf(element) {
		const key = Object.keys(element).find((name) => name.startsWith('__reactFiber$'));
		return key ? element[key] : null;
	}

	function callerOf(stack) {
		for (const line of String((stack && stack.stack) || '').split('\n').slice(1)) {
			const at = /(https?:\/\/[^\s)]+?):(\d+):(\d+)\)?$/.exec(line.trim());
			if (at && !/\/node_modules\/|\/@/.test(at[1])) return { url: at[1], line: Number(at[2]), column: Number(at[3]) };
		}
		return null;
	}

	function reactPlace(element) {
		const spots = [];
		for (let fiber = fiberOf(element); fiber; fiber = fiber.return) {
			const part = typeof fiber.type === 'string' ? undefined : fiber.type && (fiber.type.displayName || fiber.type.name);
			if (fiber._debugSource) spots.push({ path: fiber._debugSource.fileName, line: fiber._debugSource.lineNumber, column: Math.max(0, (fiber._debugSource.columnNumber || 1) - 1), part });
			else {
				const caller = callerOf(fiber._debugStack);
				if (caller) spots.push({ caller, path: new URL(caller.url).pathname, part });
			}
		}
		return spots.length ? spots : null;
	}

	function vuePlace(element) {
		let owner = element.__vueParentComponent;
		if (!owner) return null;
		const spots = [];
		for (; owner; owner = owner.parent) if (owner.type && owner.type.__file) spots.push({ path: owner.type.__file, find: { tag: tagOf(element), classes: element.getAttribute('class') || '', text: ownText(element) || '' } });
		return spots.length ? spots : null;
	}

	function astroPlace(element) {
		const file = element.getAttribute('data-astro-source-file');
		const spot = /^(\d+):(\d+)$/.exec(element.getAttribute('data-astro-source-loc') || '');
		return file && spot ? [{ path: file, line: Number(spot[1]), column: Math.max(0, Number(spot[2]) - 1) }] : null;
	}

	const madeByCode = (element) => Boolean(sveltePlace(element) || fiberOf(element) || element.__vueParentComponent || element.__vue_app__ || astroPlace(element));

	function pagePlace(element) {
		const nodes = [];
		for (let node = element; node !== document.body; node = node.parentElement) {
			if (!node || madeByCode(node)) return null;
			nodes.unshift(Array.prototype.indexOf.call(node.parentElement ? node.parentElement.children : [], node));
		}
		if (madeByCode(document.body) || document.querySelector('[data-sveltekit-preload-data], astro-island')) return null;
		return [{ page: page().split(/[?#]/)[0], nodes }];
	}

	function placeOf(element) {
		const kept = places.get(element);
		if (kept) return kept;
		const spots = sveltePlace(element) || reactPlace(element) || vuePlace(element) || astroPlace(element) || pagePlace(element);
		if (!spots) return null;
		const spot = spots.find((one) => !one.path || !READY_PARTS.test(one.path)) || spots[0];
		const users = spots.slice(spots.indexOf(spot) + 1).filter((one) => one.path && one.line !== undefined && !READY_PARTS.test(one.path));
		const place = spot.path ? Object.assign({}, spot, { path: cleanPath(spot.path), usedAt: users.slice(0, 6).map((one) => ({ path: cleanPath(one.path), line: one.line, column: one.column })) }) : spot;
		places.set(element, place);
		return place;
	}

	const sameSpot = (one, two) => Boolean(one && two && one.path && one.path === two.path && one.line !== undefined && one.line === two.line && one.column === two.column && !one.caller);

	const sameCaller = (one, two) => Boolean(one && two && one.caller && two.caller && one.caller.url === two.caller.url && one.caller.line === two.caller.line && one.caller.column === two.caller.column);

	function sameAs(element) {
		const place = placeOf(element);
		if (!place || place.nodes || place.find) return [element];
		const all = Array.from(document.getElementsByTagName(element.tagName)).filter((other) => sameSpot(placeOf(other), place) || sameCaller(placeOf(other), place));
		const outermost = all.filter((other) => !all.some((another) => another !== other && another.contains(other)));
		return outermost.includes(element) ? outermost : [element];
	}

	const VLQ = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';

	function originalSpot(map, line, column) {
		let spot = null;
		let [sourceLine, sourceColumn] = [0, 0];
		const rows = map.mappings.split(';');
		for (let row = 0; row < line && row < rows.length; row++) {
			let at = 0;
			for (const part of rows[row].split(',')) {
				const values = [];
				let [value, shift] = [0, 0];
				for (const letter of part) {
					const digit = VLQ.indexOf(letter);
					value += (digit & 31) << shift;
					if (digit & 32) shift += 5;
					else {
						values.push(value & 1 ? -(value >> 1) : value >> 1);
						[value, shift] = [0, 0];
					}
				}
				if (!values.length) continue;
				at += values[0];
				if (values.length < 4) continue;
				sourceLine += values[2];
				sourceColumn += values[3];
				if (row === line - 1 && at <= column - 1) spot = { line: sourceLine + 1, column: sourceColumn };
			}
		}
		return spot;
	}

	const maps = new Map();

	function mapOf(url) {
		if (!maps.has(url)) {
			maps.set(
				url,
				fetch(url)
					.then((response) => response.text())
					.then((code) => {
						const data = /sourceMappingURL=data:application\/json[^,]*;base64,([\w+/=]+)/.exec(code);
						return data ? JSON.parse(new TextDecoder().decode(Uint8Array.from(atob(data[1]), (letter) => letter.charCodeAt(0)))) : null;
					})
					.catch(() => null),
			);
		}
		return maps.get(url);
	}

	async function settledPlace(element) {
		const place = placeOf(element);
		if (!place || !place.caller) return place;
		const map = await mapOf(place.caller.url);
		const spot = map && originalSpot(map, place.caller.line, place.caller.column);
		if (!spot) return null;
		const settled = Object.assign({}, place, spot);
		places.set(element, settled);
		return settled;
	}

	const forSending = (place) => {
		if (!place) return null;
		if (place.nodes) return { page: place.page, nodes: place.nodes };
		if (place.find) return { path: place.path, find: place.find };
		return place.line === undefined ? null : { path: place.path, line: place.line, column: place.column, usedAt: place.usedAt };
	};

	function keyOf(element) {
		if (!keys.has(element)) keys.set(element, String(++lastKey));
		const key = keys.get(element);
		found.set(key, { element, place: placeOf(element), nth: sameAs(element).indexOf(element), tag: element.tagName, path: pathOf(element) });
		return key;
	}

	function pathOf(element) {
		const steps = [];
		for (let node = element; node && node.parentElement; node = node.parentElement) steps.unshift(Array.prototype.indexOf.call(node.parentElement.children, node));
		return steps;
	}

	function elementOf(key) {
		const known = found.get(String(key));
		if (!known) return null;
		if (known.element.isConnected) return known.element;
		let again = known.place ? Array.from(document.getElementsByTagName(known.tag)).filter((other) => sameSpot(placeOf(other), known.place))[known.nth] : null;
		if (!again) {
			again = known.path.reduce((node, step) => (node ? node.children[step] : null), document.documentElement);
			if (!again || again.tagName !== known.tag) return null;
		}
		keys.set(again, String(key));
		known.element = again;
		known.place = placeOf(again);
		return again;
	}

	const textNodes = (element) => Array.from(element.childNodes).filter((node) => node.nodeType === Node.TEXT_NODE && node.data.trim());

	function ownText(element) {
		const nodes = textNodes(element);
		return nodes.length === 1 ? nodes[0].data.trim() : null;
	}

	const kindOf = (element) => KINDS[tagOf(element)] || (element.getAttribute('role') === 'button' ? 'button' : 'part');

	function nameOf(element) {
		const text = tidy(element.getAttribute('aria-label') || element.getAttribute('alt') || element.getAttribute('placeholder') || ownText(element) || element.textContent);
		return text.length > 40 ? text.slice(0, 39).trimEnd() + '…' : text;
	}

	function looksOf(element) {
		const styles = getComputedStyle(element);
		return Object.fromEntries(LOOKS.map((name) => [name, styles.getPropertyValue(name)]));
	}

	const boxOf = (element) => {
		const box = element.getBoundingClientRect();
		return { top: Math.round(box.top), left: Math.round(box.left), width: Math.round(box.width), height: Math.round(box.height) };
	};

	function selectorOf(element) {
		const design = element.getAttribute('data-design-id');
		if (design) return '[data-design-id="' + design + '"]';
		const parts = [];
		for (let node = element, depth = 0; node && depth < 4; node = node.parentElement, depth++) {
			const tag = tagOf(node);
			if (node.id) {
				parts.unshift('#' + node.id);
				break;
			}
			if (isWhole(node)) break;
			const twins = node.parentElement ? Array.from(node.parentElement.children).filter((other) => other.tagName === node.tagName) : [];
			parts.unshift(twins.length > 1 ? tag + ':nth-of-type(' + (twins.indexOf(node) + 1) + ')' : tag);
		}
		return parts.join(' > ') || tagOf(element);
	}

	const designIdOf = (element) => {
		const owner = element.closest('[data-design-id]');
		return owner ? owner.getAttribute('data-design-id') : null;
	};

	const outerOf = (element) => (element.parentElement && !isWhole(element.parentElement) ? element.parentElement : null);

	async function describe(element) {
		const same = sameAs(element);
		const key = keyOf(element);
		const place = forSending(await settledPlace(element));
		return {
			key,
			at: place,
			nth: Math.max(0, same.indexOf(element)),
			repeats: same.length,
			tag: tagOf(element),
			kind: kindOf(element),
			name: nameOf(element),
			text: ownText(element),
			classes: element.getAttribute('class') || '',
			href: element.getAttribute('href'),
			src: element.getAttribute('src'),
			alt: element.getAttribute('alt'),
			looks: looksOf(element),
			outer: Boolean(outerOf(element)),
			selector: selectorOf(element),
			designId: designIdOf(element),
			textSnippet: tidy(element.textContent).slice(0, 120),
			rect: boxOf(element),
			path: page(),
		};
	}

	let layer = null;

	function drawingLayer() {
		if (layer) return layer;
		const host = document.createElement('nomi-canvas');
		host.style.cssText = 'all:initial;position:fixed;inset:0;z-index:2147483647;pointer-events:none;';
		const root = host.attachShadow({ mode: 'open' });
		root.innerHTML =
			'<style>div{position:fixed;box-sizing:border-box;pointer-events:none;border-radius:4px}.hover{border:1.5px dashed ' +
			LINE +
			'}.picked{border:2px solid ' +
			LINE +
			'}.peer{border:2px solid var(--tone)}b{position:absolute;left:-2px;bottom:100%;max-width:240px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;padding:2px 6px;border-radius:4px 4px 4px 0;background:' +
			LINE +
			';color:#fff;font:500 12px/16px system-ui,sans-serif}.peer b{background:var(--tone)}[data-top] b{bottom:auto;top:0}</style>';
		document.documentElement.append(host);
		layer = { host, root, boxes: new Map() };
		return layer;
	}

	const labelOf = (element) => tidy((words[kindOf(element)] || tagOf(element)) + ' ' + nameOf(element));

	function shownBoxes() {
		const boxes = [];
		if (mode === 'select' || mode === 'edit') {
			if (hovered && hovered.isConnected && !picked.some((key) => elementOf(key) === hovered)) boxes.push({ id: 'hover', look: 'hover', element: hovered, label: labelOf(hovered) });
			for (const key of picked) {
				const element = elementOf(key);
				if (element) boxes.push({ id: 'picked-' + key, look: 'picked', element, label: typing && typing.element === element ? '' : labelOf(element) });
			}
		}
		for (const peer of peers) {
			const element = peerElement(peer);
			if (element) boxes.push({ id: 'peer-' + peer.id, look: 'peer', element, label: peer.name, tone: peer.tone });
		}
		return boxes;
	}

	let drawing = 0;

	function draw() {
		cancelAnimationFrame(drawing);
		const boxes = shownBoxes();
		if (!boxes.length && !layer) return;
		const { root, boxes: drawn } = drawingLayer();
		for (const [id, box] of drawn) {
			if (!boxes.some((shown) => shown.id === id)) {
				box.remove();
				drawn.delete(id);
			}
		}
		for (const shown of boxes) {
			let box = drawn.get(shown.id);
			if (!box) {
				box = document.createElement('div');
				box.append(document.createElement('b'));
				root.append(box);
				drawn.set(shown.id, box);
			}
			const rect = shown.element.getBoundingClientRect();
			box.className = shown.look;
			box.toggleAttribute('data-top', rect.top < 22);
			box.style.cssText = `top:${rect.top - 2}px;left:${rect.left - 2}px;width:${rect.width + 4}px;height:${rect.height + 4}px;` + (shown.tone ? `--tone:${shown.tone}` : '');
			box.firstChild.textContent = shown.label;
			box.firstChild.hidden = !shown.label;
			box.firstChild.style.display = shown.label ? '' : 'none';
		}
		if (boxes.length) drawing = requestAnimationFrame(draw);
	}

	function peerElement(peer) {
		if (peer.at && peer.at.nodes) return peer.at.page === page().split(/[?#]/)[0] ? peer.at.nodes.reduce((node, step) => (node ? node.children[step] : null), document.body) : null;
		if (!peer.at) return null;
		return Array.from(document.getElementsByTagName(peer.tag || '*')).filter((element) => sameSpot(placeOf(element), peer.at))[peer.nth || 0] || null;
	}

	function pickable(target) {
		if (!isElement(target) || isOurs(target) || isWhole(target)) return null;
		const exact = target.closest('svg') || target;
		const control = exact.closest('button, a, summary, [role="button"]');
		const small = control && control !== exact && !control.querySelector('img, h1, h2, h3, p') && tidy(control.textContent).length <= 60;
		return small && !picked.some((key) => elementOf(key) === control || (elementOf(key) && control.contains(elementOf(key)))) ? control : exact;
	}

	async function choose(element) {
		if (!element) {
			picked = [];
			draw();
			post({ type: 'nomi:element-cleared' });
			return;
		}
		const key = keyOf(element);
		if (mode === 'edit') picked = [key];
		else if (!picked.includes(key)) picked = picked.concat(key);
		draw();
		post(Object.assign({ type: 'nomi:element-selected', mode }, await describe(element)));
	}

	function startTyping(element) {
		const [node] = textNodes(element);
		if (typing || !node || textNodes(element).length !== 1) return;
		const key = keyOf(element);
		typing = { element, key, node, nodes: Array.from(element.childNodes), before: node.data, editable: element.getAttribute('contenteditable') };
		element.setAttribute('contenteditable', 'plaintext-only');
		element.addEventListener('blur', keepTyping);
		element.focus();
		const range = document.createRange();
		range.selectNodeContents(node);
		getSelection().removeAllRanges();
		getSelection().addRange(range);
		draw();
	}

	function stopTyping(keep) {
		if (!typing) return;
		const { element, key, node, nodes, before, editable } = typing;
		typing = null;
		const typed = tidy(Array.from(element.childNodes).filter((child) => child.nodeType === Node.TEXT_NODE).map((child) => child.data).join(' '));
		element.removeEventListener('blur', keepTyping);
		if (editable === null) element.removeAttribute('contenteditable');
		else element.setAttribute('contenteditable', editable);
		node.data = before;
		element.replaceChildren(...nodes);
		element.blur();
		if (keep && typed && typed !== before.trim()) post({ type: 'nomi:text-typed', key, from: before.trim(), to: typed.slice(0, TEXT_MAX) });
		draw();
	}

	const keepTyping = () => stopTyping(true);

	function setText(element, text) {
		const [node] = textNodes(element);
		if (!node) return;
		const before = node.data;
		node.data = before.replace(before.trim(), () => text);
		undo.push(() => (node.data = before));
	}

	function setCss(element, css) {
		for (const name of Object.keys(css)) {
			const before = [element.style.getPropertyValue(name), element.style.getPropertyPriority(name)];
			element.style.setProperty(name, css[name], 'important');
			undo.push(() => (before[0] ? element.style.setProperty(name, before[0], before[1]) : element.style.removeProperty(name)));
		}
	}

	function setAttributes(element, values) {
		for (const name of ['src', 'href', 'alt', 'srcset']) {
			if (!(name in values)) continue;
			const before = element.getAttribute(name);
			if (values[name] === null) element.removeAttribute(name);
			else element.setAttribute(name, values[name]);
			undo.push(() => (before === null ? element.removeAttribute(name) : element.setAttribute(name, before)));
		}
	}

	function moveBy(element, steps) {
		const parent = element.parentElement;
		const next = element.nextSibling;
		const siblings = Array.from(parent.children).filter((other) => !isOurs(other));
		const target = siblings[siblings.indexOf(element) + steps];
		if (!target) return;
		parent.insertBefore(element, steps < 0 ? target : target.nextSibling);
		undo.push(() => parent.insertBefore(element, next));
	}

	function showCopy(element) {
		const copy = element.cloneNode(true);
		element.after(copy);
		undo.push(() => copy.remove());
	}

	const fits = (screens) => !screens || screens === 'all' || window.matchMedia(PHONE).matches === (screens === 'phone');

	function render() {
		while (undo.length) {
			try {
				undo.pop()();
			} catch {
				continue;
			}
		}
		for (const item of pending) {
			const element = elementOf(item.key);
			if (!element) continue;
			for (const one of sameAs(element)) {
				if (typeof item.text === 'string') setText(one, item.text);
				if (item.css && fits(item.screens)) setCss(one, item.css);
				if (item.values) setAttributes(one, item.values);
				if (item.hidden) setCss(one, { display: 'none' });
			}
			if (item.copy) showCopy(element);
			if (item.move) moveBy(element, item.move);
		}
		settled.takeRecords();
		draw();
	}

	function showTheme(css) {
		let style = document.querySelector('style[data-nomi-theme]');
		if (!css) return void (style && style.remove());
		if (!style) {
			style = document.createElement('style');
			style.setAttribute('data-nomi-theme', '');
			document.head.append(style);
		}
		style.textContent = css;
	}

	const LAYERS_MAX = 400;

	function layersOf(parent, depth, room) {
		const rows = [];
		const seen = [];
		for (const element of parent.children) {
			if (room.left <= 0) break;
			if (isOurs(element) || /^(script|style|link|template|noscript)$/.test(tagOf(element))) continue;
			const box = element.getBoundingClientRect();
			if (!box.width && !box.height && !element.children.length) continue;
			const place = placeOf(element);
			const twin = seen.find((row) => sameSpot(row.place, place));
			if (twin) {
				twin.row.count += 1;
				continue;
			}
			const kind = kindOf(element);
			const inner = tagOf(element) === 'svg' ? [] : Array.from(element.children);
			if (kind === 'part' && inner.length === 1 && ownText(element) === null) {
				rows.push(...layersOf(element, depth, room));
				continue;
			}
			room.left -= 1;
			const row = { key: keyOf(element), kind, name: kind === 'part' || kind === 'list' || kind === 'nav' || kind === 'header' || kind === 'footer' || kind === 'form' || kind === 'table' ? tidy(element.getAttribute('aria-label')) : nameOf(element), depth, count: 1 };
			seen.push({ place, row });
			rows.push(row);
			if (inner.length) rows.push(...layersOf(element, depth + 1, room));
		}
		return rows;
	}

	function coloursInUse() {
		const counts = new Map();
		for (const element of Array.from(document.body.querySelectorAll('*')).slice(0, 1500)) {
			const styles = getComputedStyle(element);
			for (const name of ['color', 'background-color']) {
				const colour = styles.getPropertyValue(name);
				if (/^rgba?\(0, 0, 0, 0\)$|^transparent$/.test(colour)) continue;
				counts.set(colour, (counts.get(colour) || 0) + 1);
			}
		}
		return Array.from(counts).sort((one, two) => two[1] - one[1]).slice(0, 8).map(([colour]) => colour);
	}

	function keepInSight(message) {
		document.documentElement.style.scrollPaddingBottom = message.bottom ? message.bottom + 'px' : '';
		document.body.style.paddingBottom = message.bottom ? message.bottom + 'px' : '';
		const element = message.bottom ? elementOf(message.key) : null;
		if (!element) return;
		const box = element.getBoundingClientRect();
		const room = window.innerHeight - message.bottom;
		if (box.top >= 16 && box.bottom <= room - 16) return;
		window.scrollBy({ top: box.top - Math.max(16, (room - box.height) / 2), behavior: 'instant' });
	}

	function setMode(next) {
		if (!MODES.includes(next)) return;
		stopTyping(true);
		if (next !== mode) {
			picked = [];
			hovered = null;
		}
		mode = next;
		document.documentElement.style.cursor = mode === 'comment' ? 'crosshair' : mode === 'select' || mode === 'edit' ? 'default' : '';
		draw();
	}

	const picks = () => mode === 'select' || mode === 'edit';

	function swallow(event) {
		if (mode === 'browse' || mode === 'draw' || isOurs(event.target)) return;
		if (typing && typing.element.contains(event.target)) return;
		event.preventDefault();
		event.stopImmediatePropagation();
	}

	for (const name of ['pointerdown', 'mousedown', 'pointerup', 'mouseup', 'touchstart', 'touchend', 'submit', 'auxclick']) window.addEventListener(name, swallow, { capture: true, passive: false });

	window.addEventListener(
		'click',
		(event) => {
			if (mode === 'browse' || mode === 'draw' || (typing && typing.element.contains(event.target))) return;
			swallow(event);
			if (typing) stopTyping(true);
			const target = pickable(event.target);
			if (picks()) return void choose(target);
			post({
				type: 'nomi:comment-pin',
				routePath: page(),
				xPct: Math.min(100, Math.max(0, (event.clientX / window.innerWidth) * 100)),
				yPct: Math.min(100, Math.max(0, (event.clientY / window.innerHeight) * 100)),
				selector: target ? selectorOf(target) : null,
				designId: target ? designIdOf(target) : null,
			});
		},
		true,
	);

	window.addEventListener(
		'dblclick',
		(event) => {
			if (mode !== 'edit') return;
			swallow(event);
			const target = pickable(event.target);
			if (target) post({ type: 'nomi:text-asked', key: keyOf(target) });
		},
		true,
	);

	window.addEventListener(
		'keydown',
		(event) => {
			if (typing) {
				if (event.key === 'Escape' || (event.key === 'Enter' && !event.shiftKey)) {
					event.preventDefault();
					stopTyping(event.key === 'Enter');
				}
				event.stopImmediatePropagation();
				return;
			}
			if (mode === 'browse') return;
			if (picks() && (event.key === 'Enter' || event.key === ' ') && document.activeElement && !isWhole(document.activeElement)) {
				swallow(event);
				return void choose(pickable(document.activeElement));
			}
			if (event.key === 'Tab') return;
			post({ type: 'nomi:canvas-key', key: event.key, shift: event.shiftKey, command: event.metaKey || event.ctrlKey });
			if (event.key === 'Escape' || ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'z')) event.preventDefault();
		},
		true,
	);

	window.addEventListener(
		'pointermove',
		(event) => {
			const now = Date.now();
			if (now - lastState >= 80) {
				lastState = now;
				pointer = { rx: Math.min(1, Math.max(0, event.clientX / window.innerWidth)), ry: Math.min(1, Math.max(0, event.clientY / window.innerHeight)) };
				tellState();
			}
			if (!picks() || event.pointerType === 'touch') return;
			const target = pickable(event.target);
			if (target === hovered) return;
			hovered = target;
			draw();
		},
		{ passive: true },
	);
	document.addEventListener('pointerleave', () => {
		hovered = null;
		draw();
	});

	let lastScroll = 0;
	window.addEventListener(
		'scroll',
		() => {
			if (Date.now() - lastScroll < 80) return;
			lastScroll = Date.now();
			tellState();
		},
		{ passive: true },
	);
	for (const name of ['hashchange', 'popstate']) window.addEventListener(name, () => tellState(true));
	for (const name of ['pushState', 'replaceState']) {
		const original = history[name];
		history[name] = function () {
			const result = original.apply(this, arguments);
			tellState(true);
			return result;
		};
	}

	function follow(message) {
		mutedUntil = Date.now() + 260;
		if (typeof message.path === 'string' && message.path && message.path !== page()) {
			if (message.path[0] === '#') location.hash = message.path;
			else if (message.path[0] === '/' && message.path[1] !== '/') location.assign(base + message.path);
		}
		window.scrollTo(typeof message.scrollX === 'number' ? message.scrollX : window.scrollX, typeof message.scrollY === 'number' ? message.scrollY : window.scrollY);
	}

	const answers = {
		'nomi:preview-sync': follow,
		'nomi:toolbar-mode': (message) => {
			words = message.words || words;
			setMode(message.mode);
		},
		'nomi:canvas-pick': (message) => {
			const element = elementOf(message.key);
			const target = element && message.outer ? outerOf(element) : element;
			if (!target) return;
			const box = target.getBoundingClientRect();
			if (box.bottom < 0 || box.top > window.innerHeight) target.scrollIntoView({ block: 'center', behavior: 'instant' });
			void choose(target);
		},
		'nomi:canvas-hover': (message) => {
			hovered = message.key ? elementOf(message.key) : null;
			draw();
		},
		'nomi:canvas-keep': (message) => {
			picked = (message.keys || []).map(String);
			draw();
		},
		'nomi:canvas-render': (message) => {
			pending = Array.isArray(message.items) ? message.items : [];
			render();
		},
		'nomi:canvas-theme': (message) => showTheme(message.css || ''),
		'nomi:canvas-type': (message) => {
			const element = elementOf(message.key);
			if (element) startTyping(element);
		},
		'nomi:canvas-sight': keepInSight,
		'nomi:canvas-peers': (message) => {
			peers = Array.isArray(message.peers) ? message.peers : [];
			draw();
		},
		'nomi:canvas-layers': () => post({ type: 'nomi:layers', layers: layersOf(document.body, 0, { left: LAYERS_MAX }), colours: coloursInUse() }),
		'nomi:canvas-where': async (message) => {
			const spots = {};
			for (const key of message.keys || []) {
				const element = elementOf(key);
				if (element) spots[key] = forSending(await settledPlace(element));
			}
			post({ type: 'nomi:where', ask: message.ask, spots });
		},
	};

	window.addEventListener('message', (event) => {
		if (event.source !== window.parent || !event.data || typeof event.data !== 'object') return;
		const answer = answers[event.data.type];
		if (answer) answer(event.data);
	});

	const settled = new MutationObserver((changes) => {
		if (!pending.length || !changes.some((change) => Array.from(change.removedNodes).some((node) => isElement(node) && Array.from(found.values()).some((known) => node === known.element || node.contains(known.element))))) return;
		render();
	});

	const greet = () => {
		settled.observe(document.documentElement, { childList: true, subtree: true });
		post({ type: 'nomi:canvas-ready' });
		tellState(true);
	};
	if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', greet, { once: true });
	else greet();
})();
