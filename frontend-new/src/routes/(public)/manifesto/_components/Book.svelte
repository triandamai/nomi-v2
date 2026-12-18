<script lang="ts">
	import { onMount, tick, type Snippet } from 'svelte';
	import { prefersReducedMotion } from 'svelte/motion';
	import { ChevronLeft, ChevronRight } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import { bindLeaves, curl, foldAngle, pagesInView, releaseTo, settle, slideAngle, turnedFor, type Corner, type Point, type Side } from '$lib/waitlist/book';

	export type BookPage = { id: string; cover?: boolean; content: Snippet<[boolean]> };

	type Props = { pages: BookPage[]; end: Snippet<[boolean]>; label: string };

	let { pages, end, label }: Props = $props();

	type Hold = {
		id: number;
		startX: number;
		startY: number;
		side: 'left' | 'right';
		corner: Corner;
		grab: number;
		width: number;
		leaf: number;
		from: Side;
		live: boolean;
		angle: number;
		velocity: number;
		time: number;
		began: number;
		travel: number;
	};

	const WIDE = '(min-width: 960px)';
	const INTERACTIVE = 'a, button, input, select, textarea, label, summary, [contenteditable]';
	const isTurning = (angle: number) => angle > 0.05 && angle < 179.95;

	let spread = $state(false);
	let turned = $state(0);
	let angles = $state<number[]>([]);
	let corners = $state<Corner[]>([]);
	let pageWidth = $state(0);
	let pageHeight = $state(0);
	let held = $state(-1);
	let dragging = $state(false);
	let moved = $state(false);
	let fades = $state(0);
	let stage = $state<HTMLElement>();
	let book = $state<HTMLElement>();

	let velocities: number[] = [];
	let hold: Hold | null = null;
	let frame = 0;
	let clock = 0;
	let idle = 0;
	let locked = false;
	let inView = true;

	const leaves = $derived(bindLeaves(pages, spread));
	const total = $derived(pages.length);
	const shown = $derived(pagesInView(turned, spread));
	const atEnd = $derived(turned === leaves.length);
	const open = $derived(turned > 0 || dragging);
	const counter = $derived(
		shown.length === 2 ? m.manifesto_book_pages({ from: shown[0], to: shown[1], total }) : m.manifesto_book_page({ page: shown[0], total }),
	);
	const curls = $derived(angles.map((angle, index) => curl(angle, pageWidth, pageHeight, corners[index] ?? 'bottom')));
	const read = $derived(spread ? 0 : angles.filter((angle) => angle >= 90).length);
	const lifted = $derived.by(() => {
		const index = held >= 0 ? held : angles.findIndex(isTurning);
		return index >= 0 ? { lift: Math.sin((angles[index] * Math.PI) / 180), stripe: curls[index].castStripe } : null;
	});
	const coverDown = $derived(Math.min(Math.max(((angles[0] ?? 0) - 168) / 12, 0), 1));
	const rightStack = $derived(stack(leaves.length - turned, 1));
	const leftStack = $derived(stack(turned, -1));

	function stack(count: number, direction: 1 | -1) {
		const edges = Array.from({ length: Math.min(count, 5) }, (_, layer) => {
			const offset = (layer + 1) * 1.25;
			return `${direction * offset}px ${offset}px 0 -0.5px var(--bk-edge-${layer % 2})`;
		});
		return [...edges, 'var(--bk-ground)'].join(', ');
	}

	function polygon(points: readonly Point[]) {
		if (points.length < 3) return 'polygon(0 0, 0 0, 0 0)';
		return `polygon(${points.map(([x, y]) => `${x.toFixed(1)}px ${y.toFixed(1)}px`).join(', ')})`;
	}

	function pageNumber(leaf: number, back: boolean) {
		return spread ? leaf * 2 + (back ? 1 : 0) : leaf;
	}

	function layer(index: number, angle: number) {
		const count = leaves.length;
		const rest = angle < 90 ? 2 * count - index : index + 1;
		return held === index || isTurning(angle) ? rest + 2 * count + 1 : rest;
	}

	function step(now: number) {
		const dt = Math.min((now - clock) / 1000, 1 / 30);
		clock = now;
		let busy = false;
		for (let index = 0; index < angles.length; index++) {
			if (index === held) continue;
			const target = index < turned ? 180 : 0;
			if (angles[index] === target && velocities[index] === 0) continue;
			const next = settle(angles[index], velocities[index], target, dt);
			angles[index] = next.angle;
			velocities[index] = next.velocity;
			if (!next.done) busy = true;
		}
		frame = busy ? requestAnimationFrame(step) : 0;
	}

	function land() {
		if (prefersReducedMotion.current) {
			angles = angles.map((_, index) => (index < turned ? 180 : 0));
			velocities = angles.map(() => 0);
			fades += 1;
			return;
		}
		if (frame) return;
		clock = performance.now();
		frame = requestAnimationFrame(step);
	}

	function go(target: number) {
		const next = Math.max(0, Math.min(leaves.length, target));
		if (next === turned) return;
		for (let index = Math.min(turned, next); index < Math.max(turned, next); index++) {
			if (!isTurning(angles[index])) corners[index] = 'bottom';
		}
		turned = next;
		if (next > 1) moved = true;
		land();
	}

	async function turnFromControls(direction: 1 | -1) {
		const controls = stage?.querySelector('.bk-controls');
		const focused = controls?.contains(document.activeElement) ?? false;
		go(turned + direction);
		if (!focused) return;
		await tick();
		const buttons = controls?.querySelectorAll('button') ?? [];
		const forwardButton = turned > 0 && !atEnd && direction === 1;
		buttons[forwardButton ? 1 : 0]?.focus();
	}

	function grip(dx: number) {
		if (!hold) return false;
		const forward = dx < 0;
		if (spread && turned > 0 && (hold.side === 'right') !== forward) return false;
		const leaf = forward ? turned : turned - 1;
		if (leaf < 0 || leaf >= leaves.length) return false;
		hold.leaf = leaf;
		corners[leaf] = hold.corner;
		hold.from = forward ? 0 : 180;
		hold.angle = angles[leaf];
		hold.live = true;
		held = leaf;
		dragging = true;
		moved = true;
		getSelection()?.removeAllRanges();
		return true;
	}

	function follow(angle: number) {
		if (!hold) return;
		const now = performance.now();
		const dt = Math.max(now - hold.time, 8) / 1000;
		hold.velocity = hold.velocity * 0.5 + ((angle - hold.angle) / dt) * 0.5;
		hold.angle = angle;
		hold.time = now;
		angles[hold.leaf] = angle;
	}

	function letGo(done: Hold, cancelled: boolean) {
		held = -1;
		dragging = false;
		const target = cancelled ? done.from : releaseTo(done.from, done.angle, done.velocity);
		velocities[done.leaf] = cancelled ? 0 : done.velocity;
		turned = target === 180 ? done.leaf + 1 : done.leaf;
		land();
	}

	function press(event: PointerEvent) {
		if (hold || !event.isPrimary || event.button !== 0 || !book) return;
		if ((event.target as Element).closest(INTERACTIVE)) return;
		const rect = book.getBoundingClientRect();
		const x = event.clientX - rect.left;
		const now = performance.now();
		hold = {
			id: event.pointerId,
			startX: event.clientX,
			startY: event.clientY,
			side: x >= 0 ? 'right' : 'left',
			corner: event.clientY - rect.top > rect.height / 2 ? 'bottom' : 'top',
			grab: Math.abs(x),
			width: rect.width,
			leaf: -1,
			from: 0,
			live: false,
			angle: 0,
			velocity: 0,
			time: now,
			began: now,
			travel: 0,
		};
	}

	function drag(event: PointerEvent) {
		if (!hold || event.pointerId !== hold.id) return;
		const dx = event.clientX - hold.startX;
		const dy = event.clientY - hold.startY;
		if (!hold.live) {
			if (Math.abs(dy) > 10 && Math.abs(dy) > Math.abs(dx)) {
				hold = null;
				return;
			}
			if (Math.abs(dx) < 8) return;
			if (!grip(dx)) {
				hold = null;
				return;
			}
			(event.currentTarget as Element).setPointerCapture(event.pointerId);
		}
		follow(spread ? foldAngle(hold.from, hold.grab, hold.width, dx) : slideAngle(hold.from, hold.width, dx));
	}

	function release(event: PointerEvent) {
		if (!hold || event.pointerId !== hold.id) return;
		const done = hold;
		hold = null;
		if (done.live) {
			letGo(done, event.type !== 'pointerup');
			return;
		}
		if (event.type !== 'pointerup' || Math.abs(event.clientX - done.startX) >= 8 || performance.now() - done.began > 600) return;
		if (turned === 0) {
			go(1);
			return;
		}
		const at = (done.side === 'right' ? done.grab : -done.grab) / done.width;
		if (at > 0.55) go(turned + 1);
		else if (spread ? at < -0.55 : at < 0.25) go(turned - 1);
	}

	function wheel(event: WheelEvent) {
		const dx = event.deltaMode === 1 ? event.deltaX * 16 : event.deltaX;
		if (Math.abs(dx) < 1 || Math.abs(dx) <= Math.abs(event.deltaY)) return;
		event.preventDefault();
		clearTimeout(idle);
		idle = window.setTimeout(wheelEnd, 140);
		if (locked || (hold && hold.id !== -1) || !book) return;
		if (!hold) {
			const now = performance.now();
			hold = {
				id: -1,
				startX: 0,
				startY: 0,
				side: dx > 0 ? 'right' : 'left',
				corner: 'bottom',
				grab: 0,
				width: book.getBoundingClientRect().width,
				leaf: -1,
				from: 0,
				live: false,
				angle: 0,
				velocity: 0,
				time: now,
				began: now,
				travel: 0,
			};
			if (!grip(-dx)) {
				hold = null;
				locked = true;
				return;
			}
		}
		hold.travel -= dx;
		const angle = slideAngle(hold.from, hold.width, hold.travel);
		follow(angle);
		if (angle === 180 - hold.from) {
			const done = hold;
			hold = null;
			locked = true;
			letGo(done, false);
		}
	}

	function wheelEnd() {
		locked = false;
		if (hold?.id !== -1) return;
		const done = hold;
		hold = null;
		letGo(done, false);
	}

	function key(event: KeyboardEvent) {
		if (!inView || event.defaultPrevented || event.altKey || event.ctrlKey || event.metaKey) return;
		if ((event.target as Element | null)?.closest?.('input, textarea, select, [contenteditable]')) return;
		if (event.key === 'ArrowRight') go(turned + 1);
		else if (event.key === 'ArrowLeft') go(turned - 1);
	}

	function regroup(wide: boolean) {
		const page = pagesInView(turned, spread)[0];
		const count = wide ? Math.ceil(pages.length / 2) : pages.length;
		hold = null;
		held = -1;
		dragging = false;
		turned = Math.min(turnedFor(page, wide), count);
		spread = wide;
		angles = Array.from({ length: count }, (_, index) => (index < turned ? 180 : 0));
		corners = angles.map(() => 'bottom');
		velocities = angles.map(() => 0);
	}

	onMount(() => {
		const query = matchMedia(WIDE);
		const change = () => regroup(query.matches);
		regroup(query.matches);
		query.addEventListener('change', change);
		stage?.addEventListener('wheel', wheel, { passive: false });
		const observer = new IntersectionObserver((entries) => (inView = entries.some((entry) => entry.isIntersecting)));
		if (stage) observer.observe(stage);
		return () => {
			query.removeEventListener('change', change);
			stage?.removeEventListener('wheel', wheel);
			observer.disconnect();
			cancelAnimationFrame(frame);
			clearTimeout(idle);
		};
	});
</script>

<svelte:window onkeydown={key} onpointerup={release} onpointercancel={release} />

<section class="bk" bind:this={stage} aria-label={label} data-mode={spread ? 'spread' : 'single'}>
	<div class="bk-desk" data-nv-aura-backdrop aria-hidden="true"></div>

	<div class="bk-scene">
		<div
			class="bk-book"
			role="presentation"
			bind:this={book}
			bind:clientWidth={pageWidth}
			bind:clientHeight={pageHeight}
			data-open={open ? '' : undefined}
			data-dragging={dragging ? '' : undefined}
			data-fade={fades % 2 ? 'odd' : fades ? 'even' : undefined}
			onpointerdown={press}
			onpointermove={drag}
		>
			<div class="bk-base" aria-hidden="true" style:opacity={coverDown} style:box-shadow={leftStack}></div>
			{#if !spread}
				<div class="bk-spine" aria-hidden="true" data-shown={read > 0 ? '' : undefined}></div>
			{/if}

			<div class="bk-board" inert={!atEnd} data-shown={atEnd ? '' : undefined} style:box-shadow={rightStack}>
				<div class="bk-card">{@render end(atEnd)}</div>
				<div class="bk-pocket" aria-hidden="true"></div>
			</div>

			{#each leaves as leaf, index (leaf.front.id)}
				{@const angle = angles[index] ?? 0}
				{@const bend = curls[index]}
				<div
					class="bk-leaf"
					data-away={!spread && angle === 180 && held !== index ? '' : undefined}
					data-turning={held === index || isTurning(angle) ? '' : undefined}
					style:z-index={layer(index, angle)}
					style:opacity={!spread && angle > 168 ? (180 - angle) / 12 : undefined}
					style:--s={Math.sin((angle * Math.PI) / 180)}
					style:--front-clip={bend && angle > 0 ? polygon(bend.front) : undefined}
					style:--flap-clip={bend && angle > 0 ? (angle === 180 ? 'none' : polygon(bend.flap)) : undefined}
					style:--flap-matrix={bend && angle > 0 ? `matrix(${bend.matrix.map((value) => value.toFixed(4)).join(', ')})` : undefined}
					style:--flap-angle={bend ? `${bend.flapStripe.angle.toFixed(2)}deg` : undefined}
					style:--flap-at={bend ? `${bend.flapStripe.at.toFixed(1)}px` : undefined}
				>
					{@render face(leaf.front, pageNumber(index, false), false)}
					<div class="bk-flap">
						{#if leaf.back}
							{@render face(leaf.back, pageNumber(index, true), true)}
						{:else}
							<div class="bk-face bk-back bk-blank" aria-hidden="true"></div>
						{/if}
					</div>
				</div>
			{/each}

			<div
				class="bk-cast"
				aria-hidden="true"
				style:z-index={2 * leaves.length + 1}
				style:--lift={lifted?.lift ?? 0}
				style:--cast-angle={lifted ? `${lifted.stripe.angle.toFixed(2)}deg` : undefined}
				style:--cast-at={lifted ? `${lifted.stripe.at.toFixed(1)}px` : undefined}
			></div>
		</div>
	</div>

	<div class="bk-controls">
		{#if turned === 0}
			<Button variant="primary" class="bk-open" onclick={() => turnFromControls(1)}>{m.manifesto_book_open()}</Button>
		{:else}
			<Button variant="secondary" iconOnly ariaLabel={m.manifesto_book_prev()} class="bk-turn" onclick={() => turnFromControls(-1)}>
				<Icon icon={ChevronLeft} size={18} />
			</Button>
			<p class="bk-count" aria-live="polite">{counter}</p>
			<Button variant="secondary" iconOnly ariaLabel={m.manifesto_book_next()} class="bk-turn" disabled={atEnd} onclick={() => turnFromControls(1)}>
				<Icon icon={ChevronRight} size={18} />
			</Button>
		{/if}
	</div>
	<p class="bk-hint" data-hidden={turned === 0 || moved ? '' : undefined}>{m.manifesto_book_hint()}</p>
</section>

{#snippet face(page: BookPage, number: number, back: boolean)}
	{@const visible = shown.includes(number)}
	<div class="bk-face" class:bk-back={back} data-kind={page.cover ? 'cover' : 'page'} data-page={page.id} data-shown={visible ? '' : undefined}>
		<div class="bk-body">{@render page.content(visible)}</div>
		{#if !page.cover}
			<span class="bk-folio" aria-hidden="true">{number}</span>
		{/if}
	</div>
{/snippet}

<style>
	.bk {
		--w: min(460px, calc(100vw - 2 * var(--ps-gutter)));
		--ratio: 1.52;
		--fs: 4.5;
		--bk-r: 6px;
		--bk-grain: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='180' height='180'%3E%3Cfilter id='g'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='.8' numOctaves='2' stitchTiles='stitch'/%3E%3CfeColorMatrix type='saturate' values='0'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23g)' opacity='.05'/%3E%3C/svg%3E");
		--bk-edge-0: color-mix(in oklch, var(--nv-surface) 90%, var(--nv-text));
		--bk-edge-1: color-mix(in oklch, var(--nv-surface) 80%, var(--nv-text));
		--bk-ground: 4px 12px 22px -8px oklch(0 0 0 / 0.24), 18px 38px 64px -22px oklch(0 0 0 / 0.34);
		--tilt-x: 12deg;
		--tilt-z: -3deg;
		--closed-scale: 0.86;
		position: relative;
		isolation: isolate;
		width: min(1120px, 100% - 2 * var(--ps-gutter));
		margin: clamp(12px, 2.5vh, 28px) auto clamp(56px, 9vw, 112px);
		padding: clamp(28px, 6vh, 64px) 0 clamp(20px, 3.5vh, 36px);
		overflow-x: clip;
		border-radius: calc(var(--nv-r-xl) + 10px);
		background: var(--nv-surface-2);
	}

	.bk-desk {
		position: absolute;
		inset: 0;
		z-index: -1;
		border-radius: inherit;
	}

	.bk-scene {
		container-type: inline-size;
		display: flex;
		justify-content: center;
		perspective: 1800px;
	}

	.bk-book {
		position: relative;
		width: var(--w);
		aspect-ratio: 1 / var(--ratio);
		transform: translateX(0) rotateX(var(--tilt-x)) rotateZ(var(--tilt-z)) scale(var(--closed-scale));
		cursor: pointer;
		touch-action: pan-y pinch-zoom;
		-webkit-tap-highlight-color: transparent;
		transition:
			transform 760ms cubic-bezier(0.2, 0, 0, 1),
			translate 220ms ease-out;
		animation: bk-arrive 1100ms cubic-bezier(0.2, 0, 0, 1) 120ms backwards;
	}

	.bk-book[data-open] {
		transform: translateX(0) rotateX(0deg) rotateZ(0deg) scale(1);
		cursor: grab;
	}

	.bk[data-mode='single'] {
		--w: min(460px, calc(100vw - 2 * var(--ps-gutter) - 18px));
	}

	.bk[data-mode='single'] .bk-book[data-open] {
		transform: translateX(9px) rotateX(0deg) rotateZ(0deg) scale(1);
	}

	.bk[data-mode='single'] .bk-face:not(.bk-back, [data-kind='cover']) {
		background-image: linear-gradient(to right, oklch(0 0 0 / 0.1), oklch(0 0 0 / 0.035) 10px, transparent 30px), var(--bk-grain);
	}

	.bk[data-mode='spread'] .bk-book[data-open] {
		transform: translateX(calc(var(--w) / 2)) rotateX(0deg) rotateZ(0deg) scale(1);
	}

	.bk-book[data-dragging] {
		cursor: grabbing;
		-webkit-user-select: none;
		user-select: none;
	}

	.bk-base,
	.bk-board,
	.bk-leaf,
	.bk-flap,
	.bk-face,
	.bk-cast {
		position: absolute;
		inset: 0;
	}

	.bk-base {
		inset: 0 100% 0 -100%;
		border-radius: var(--bk-r) 0 0 var(--bk-r);
	}

	.bk[data-mode='single'] .bk-base {
		display: none;
	}

	.bk-spine {
		position: absolute;
		inset-block: 0;
		right: 100%;
		width: calc((100cqi - var(--w)) / 2 + 9px);
		background-color: var(--nv-surface);
		background-image:
			linear-gradient(to right, transparent calc(100% - 22px), oklch(0 0 0 / 0.035) calc(100% - 8px), oklch(0 0 0 / 0.1)),
			var(--bk-grain);
		box-shadow: 0 1.25px 0 -0.5px var(--bk-edge-0), 0 2.5px 0 -1px var(--bk-edge-1), var(--bk-ground);
		opacity: 0;
		transition: opacity 360ms ease-out;
	}

	.bk-spine[data-shown] {
		opacity: 1;
	}

	.bk-board {
		overflow: hidden;
		container-type: inline-size;
		border-radius: 0 calc(var(--bk-r) * 1.5) calc(var(--bk-r) * 1.5) 0;
		background-color: var(--nv-accent);
		background-image: linear-gradient(100deg, oklch(1 0 0 / 0.12), transparent 40%, oklch(0 0 0 / 0.12)), var(--bk-grain);
		cursor: auto;
	}

	.bk-card {
		position: absolute;
		inset: 9cqi 8cqi 9cqi;
		padding: 8cqi 7cqi 20cqi;
		border-radius: 1.4cqi;
		background-color: var(--nv-surface);
		background-image: var(--bk-grain);
		box-shadow: var(--nv-panel-shadow), var(--nv-shadow-float);
		color: var(--nv-text);
		font-size: calc(var(--fs) * 1cqi);
		line-height: 1.5;
		transform: translateY(7cqi);
		transition: transform 800ms cubic-bezier(0.2, 0, 0, 1) 260ms;
	}

	.bk-board[data-shown] .bk-card {
		transform: translateY(0);
	}

	.bk-pocket {
		position: absolute;
		inset: auto 0 0;
		height: 19%;
		background-color: color-mix(in oklch, var(--nv-accent) 88%, black);
		background-image: linear-gradient(to bottom, oklch(1 0 0 / 0.16), transparent 3px), var(--bk-grain);
		clip-path: polygon(0 22%, 100% 0, 100% 100%, 0 100%);
		box-shadow: inset 0 1px 0 oklch(1 0 0 / 0.2);
		pointer-events: none;
	}

	.bk-leaf,
	.bk-flap {
		pointer-events: none;
	}

	.bk-leaf[data-away] {
		visibility: hidden;
	}

	.bk-leaf[data-turning] .bk-flap {
		filter: drop-shadow(0 1px 1.5px oklch(0 0 0 / calc(var(--s) * 0.14))) drop-shadow(0 8px 16px oklch(0 0 0 / calc(var(--s) * 0.16)));
	}

	.bk-face {
		overflow: hidden;
		container-type: inline-size;
		border-radius: 0 var(--bk-r) var(--bk-r) 0;
		background-color: var(--nv-surface);
		background-image: linear-gradient(to right, oklch(0 0 0 / 0.07), transparent 8%), var(--bk-grain);
		clip-path: var(--front-clip, none);
		pointer-events: none;
	}

	.bk-face[data-shown] {
		pointer-events: auto;
	}

	.bk-back {
		border-radius: var(--bk-r) 0 0 var(--bk-r);
		background-image: linear-gradient(to left, oklch(0 0 0 / 0.07), transparent 8%), var(--bk-grain);
		transform-origin: 0 0;
		transform: var(--flap-matrix, none);
		clip-path: var(--flap-clip, polygon(0 0, 0 0, 0 0));
	}

	.bk-back::after {
		content: '';
		position: absolute;
		inset: 0;
		z-index: 1;
		background: linear-gradient(
			var(--flap-angle, 90deg),
			oklch(0 0 0 / calc(var(--s, 0) * 0.2)) var(--flap-at, 0px),
			oklch(0 0 0 / calc(var(--s, 0) * 0.06)) calc(var(--flap-at, 0px) + 8px),
			oklch(1 0 0 / calc(var(--s, 0) * 0.1)) calc(var(--flap-at, 0px) + 18px),
			transparent calc(var(--flap-at, 0px) + 44px)
		);
		pointer-events: none;
	}

	.bk-blank {
		background-color: color-mix(in oklch, var(--nv-surface) 98%, var(--nv-text));
	}

	.bk-face[data-kind='cover'] {
		border-radius: 0 calc(var(--bk-r) * 1.5) calc(var(--bk-r) * 1.5) 0;
		background-color: var(--nv-accent);
		background-image:
			linear-gradient(
				to right,
				transparent 5.2%,
				oklch(0 0 0 / 0.16) 5.2%,
				oklch(0 0 0 / 0.16) 5.6%,
				oklch(1 0 0 / 0.16) 5.6%,
				oklch(1 0 0 / 0.16) 6%,
				transparent 6%
			),
			linear-gradient(100deg, oklch(1 0 0 / 0.14), transparent 38%, oklch(0 0 0 / 0.14)),
			var(--bk-grain);
		color: var(--nv-accent-ink);
	}

	.bk-body {
		position: relative;
		height: 100%;
		padding: 10cqi 9cqi 13cqi;
		font-size: calc(var(--fs) * 1cqi);
		line-height: 1.55;
	}

	.bk-face[data-kind='cover'] .bk-body {
		padding: 10cqi 9cqi 10cqi 14cqi;
	}

	.bk-folio {
		position: absolute;
		inset-block-end: 6cqi;
		inset-inline-end: 9cqi;
		color: var(--nv-text-3);
		font-size: calc(var(--fs) * 0.66cqi);
		font-variant-numeric: tabular-nums;
	}

	.bk-back .bk-folio {
		inset-inline: 9cqi auto;
	}

	.bk-cast {
		background: linear-gradient(
			var(--cast-angle, 90deg),
			oklch(0 0 0 / calc(var(--lift, 0) * 0.26)) var(--cast-at, 0px),
			oklch(0 0 0 / calc(var(--lift, 0) * 0.1)) calc(var(--cast-at, 0px) + 10px),
			transparent calc(var(--cast-at, 0px) + 20px + var(--lift, 0) * 34px)
		);
		pointer-events: none;
	}

	.bk-controls {
		position: relative;
		z-index: 1;
		display: flex;
		min-height: 48px;
		align-items: center;
		justify-content: center;
		gap: 16px;
		margin-top: clamp(24px, 4.5vh, 44px);
		padding-inline: var(--ps-gutter);
	}

	.bk-controls :global(.nv-btn.bk-open) {
		height: 48px;
		padding-inline: 22px;
		border-radius: var(--nv-r-md);
		font-size: 14.5px;
	}

	.bk-controls :global(.nv-btn.bk-turn) {
		width: 44px;
		height: 44px;
		border-radius: var(--nv-r-pill);
	}

	.bk-count {
		min-width: 0;
		margin: 0;
		color: var(--nv-text-2);
		font-size: 14px;
		font-variant-numeric: tabular-nums;
		text-align: center;
	}

	.bk-hint {
		margin: 10px 0 0;
		padding-inline: var(--ps-gutter);
		color: var(--nv-text-3);
		font-size: 13px;
		text-align: center;
		transition:
			opacity 300ms ease-out,
			visibility 300ms;
	}

	.bk-hint[data-hidden] {
		visibility: hidden;
		opacity: 0;
	}

	@media (min-width: 960px) {
		.bk {
			--w: clamp(320px, min(calc((100vw - 2 * var(--ps-gutter)) / 2 - 28px), calc((100svh - 250px) / 1.36)), 460px);
			--ratio: 1.36;
			--fs: 4.1;
			--tilt-x: 15deg;
			--tilt-z: -4deg;
			--closed-scale: 0.94;
		}
	}

	@media (max-width: 640px) {
		.bk {
			width: 100%;
			border-radius: 0;
		}
	}

	@media (hover: hover) and (prefers-reduced-motion: no-preference) {
		.bk-book:not([data-open]):hover {
			translate: 0 -4px;
		}
	}

	@keyframes bk-arrive {
		from {
			opacity: 0;
			translate: 0 -7%;
			rotate: 1 -0.3 0.45 30deg;
		}
	}

	@keyframes bk-fade-odd {
		from {
			opacity: 0.55;
		}
	}

	@keyframes bk-fade-even {
		from {
			opacity: 0.55;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.bk-book {
			transition: none;
			animation: bk-fade-even 300ms ease-out backwards;
		}

		.bk-book[data-fade='odd'] {
			animation-name: bk-fade-odd;
		}

		.bk-card {
			transition: none;
			transform: none;
		}

		.bk-hint {
			transition: none;
		}
	}
</style>
