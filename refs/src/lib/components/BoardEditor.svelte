<script lang="ts">
	import { tick, untrack } from 'svelte';
	import { enhance } from '$app/forms';
	import { beforeNavigate, goto } from '$app/navigation';
	import { page } from '$app/state';
	import { ArrowLeftRight, Download, Move, Plus, Trash2, Undo2, X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import BoardSheet from '$refs/components/BoardSheet.svelte';
	import Dock from '$refs/components/Dock.svelte';
	import EndlessWall from '$refs/components/EndlessWall.svelte';
	import FloatingBar from '$refs/components/FloatingBar.svelte';
	import Quiet from '$refs/components/Quiet.svelte';
	import SiteShell from '$refs/components/SiteShell.svelte';
	import SmallWindow from '$refs/components/SmallWindow.svelte';
	import { boardSaver, type SaveStatus } from '$refs/board-saver';
	import { drawBoard } from '$refs/draw-board';
	import {
		addDesigns,
		BOARD,
		isDesign,
		LONGEST_BOARD_TITLE,
		putDesign,
		refsOn,
		slideFocus,
		slotsIn,
		swapTiles,
		TEMPLATES,
		withTemplate,
		type Layout,
		type TemplateKey,
		type Tile,
	} from '$refs/moodboard';
	import type { SearchInput } from '$refs/search-query';
	import type { Board, SaveAnswer } from '$server/boards';
	import type { CategoryCounts, RefCard } from '$server/search';

	type Wall = { input: SearchInput; refs: RefCard[]; total: number; counts: CategoryCounts };
	let { board, wall }: { board: Board; wall: Wall } = $props();

	const TRAY_COLUMNS = { wide: 2, phone: 3 };
	const DRAG_STARTS = 5;
	const GLIDE_MS = 280;
	const KEY_STEP = 24;
	const MOST_SWATCHES = 6;
	const ARROWS: Record<string, [number, number]> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };

	type Mode = 'select' | 'swap' | 'slide';
	type Hold = { pointer: number; x: number; y: number; at: number | null; ref: RefCard | null; moving: HTMLElement | null; isMoved: boolean };

	const first = untrack(() => board);
	let title = $state(first.title);
	let layout = $state.raw<Layout>({ template: first.template, tiles: first.tiles });
	let designs = $state.raw(first.designs);
	let earlier = $state.raw<Layout[]>([]);
	let selected = $state<number | null>(null);
	let mode = $state<Mode>('select');
	let target = $state<number | null>(null);
	let carried = $state.raw<RefCard | null>(null);
	let status = $state.raw<SaveStatus>({ name: 'saved' });
	let notice = $state('');
	let isDrawing = $state(false);
	let stage = $state<HTMLElement>();
	let ghost = $state<HTMLElement>();
	let tray = $state<HTMLElement>();
	let deleting = $state<SmallWindow>();
	let leaving = $state<SmallWindow>();
	let leave = () => {};
	let mayLeave = false;
	let hold: Hold | null = null;
	let skipClick = false;

	const onBoard = $derived(refsOn(layout.tiles));
	const used = $derived(layout.tiles.filter(Boolean).length);
	const picked = $derived(selected === null ? null : layout.tiles[selected]);
	const swatches = $derived([...new Set(onBoard.flatMap((ref) => designs[ref].palette))].slice(0, MOST_SWATCHES));
	const line = $derived.by(() => {
		if (mode === 'swap') return 'Choose the other place';
		if (mode === 'slide') return 'Drag the picture';
		if (isDesign(picked)) return designs[picked.ref].title;
		return picked ? picked.colour : 'Pick a design or a colour';
	});

	const saver = boardSaver(
		first.version,
		async (body): Promise<SaveAnswer> => {
			const answer = await fetch(`/boards/${first.id}/save`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body), keepalive: true });
			if (answer.status === 401) return { problem: 'Sign in again to save this.' };
			if (!answer.ok) throw new Error();
			return answer.json();
		},
		(next) => (status = next),
	);
	const save = () => saver.change({ title, ...layout });

	beforeNavigate(async ({ to, delta, willUnload, cancel }) => {
		if (willUnload || mayLeave || !to || to.url.pathname === page.url.pathname || !saver.hasUnsaved()) return;
		cancel();
		leave = () => {
			mayLeave = true;
			if (delta) history.go(delta);
			else goto(to.url);
		};
		await saver.flush();
		if (saver.hasUnsaved()) leaving?.open();
		else leave();
	});

	const placesOnStage = () => [...(stage?.querySelectorAll<HTMLElement>('[data-place]') ?? [])];

	async function glide(change: () => void, released?: HTMLElement | null) {
		const before = new Map(placesOnStage().map((place) => [place.dataset.key, place.getBoundingClientRect()]));
		if (released) released.style.transform = '';
		change();
		await tick();
		if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;
		for (const place of placesOnStage()) {
			const from = before.get(place.dataset.key);
			const to = place.getBoundingClientRect();
			if (!from || (Math.abs(from.x - to.x) < 1 && Math.abs(from.y - to.y) < 1 && Math.abs(from.width - to.width) < 1)) continue;
			const start = `translate(${from.x - to.x}px, ${from.y - to.y}px) scale(${from.width / to.width}, ${from.height / to.height})`;
			place.animate(
				[
					{ transform: start, transformOrigin: '0 0' },
					{ transform: 'none', transformOrigin: '0 0' },
				],
				{ duration: GLIDE_MS, easing: 'cubic-bezier(0.2, 0.8, 0.2, 1)' },
			);
		}
	}

	function change(next: Layout, released?: HTMLElement | null) {
		earlier = [...earlier, layout];
		notice = '';
		glide(() => (layout = next), released);
		save();
	}

	const changeTiles = (tiles: (Tile | null)[], released?: HTMLElement | null) => change({ ...layout, tiles }, released);

	function clearSelection() {
		selected = null;
		mode = 'select';
	}

	function undo() {
		const last = earlier.at(-1);
		if (!last) return;
		clearSelection();
		earlier = earlier.slice(0, -1);
		glide(() => (layout = last));
		save();
	}

	function useTemplate(key: TemplateKey) {
		const next = withTemplate(layout, key, designs);
		if (!next || key === layout.template) return;
		clearSelection();
		change(next);
	}

	const learn = ({ id, title: name, width, height, colour }: RefCard) => {
		designs = { ...designs, [id]: designs[id] ?? { title: name, width: width!, height: height!, palette: colour ? [colour] : [] } };
	};

	function toggle(ref: RefCard) {
		if (skipClick) return void (skipClick = false);
		if (onBoard.includes(ref.id)) return changeTiles(layout.tiles.map((tile) => (isDesign(tile) && tile.ref === ref.id ? null : tile)));
		learn(ref);
		if (selected !== null) {
			changeTiles(putDesign(layout.tiles, selected, ref.id, designs));
			return clearSelection();
		}
		const next = addDesigns(layout, [ref.id], designs);
		if (next) change(next);
		else notice = `The board is full. Remove a design first, or choose one here to replace it.`;
	}

	function choose(at: number) {
		if (skipClick) return void (skipClick = false);
		notice = '';
		if (mode === 'swap' && selected !== null) {
			if (selected !== at) changeTiles(swapTiles(layout.tiles, selected, at));
			return clearSelection();
		}
		if (mode === 'slide' && selected === at) return;
		mode = 'select';
		selected = selected === at ? null : at;
	}

	async function focusPlace(at: number | null) {
		await tick();
		stage?.querySelector<HTMLElement>(`[data-place="${at}"] .spot`)?.focus({ preventScroll: true });
	}

	function useMode(next: Mode) {
		mode = next;
		focusPlace(selected);
	}

	function finish() {
		focusPlace(selected);
		clearSelection();
	}

	function setTile(tile: Tile | null) {
		if (selected === null) return;
		changeTiles(layout.tiles.with(selected, tile));
		if (!tile) finish();
	}

	const placeUnder = (x: number, y: number) => {
		const places = document.elementsFromPoint(x, y).map((element) => element.closest<HTMLElement>('[data-place]'));
		const under = places.find((place) => place && stage?.contains(place) && place !== hold?.moving);
		return under ? Number(under.dataset.place) : null;
	};

	function grab(event: PointerEvent, at: number | null, ref: RefCard | null = null) {
		skipClick = false;
		if (event.button !== 0 || (at !== null && !layout.tiles[at])) return;
		if (event.pointerType !== 'mouse' && (at === null || selected !== at)) return;
		(event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
		hold = { pointer: event.pointerId, x: event.clientX, y: event.clientY, at, ref, moving: null, isMoved: false };
	}

	function slideBy(at: number, x: number, y: number) {
		const tile = layout.tiles[at];
		if (!isDesign(tile)) return;
		const focus = slideFocus(tile, { x, y }, designs[tile.ref], slotsIn(layout.template)[at]);
		layout = { ...layout, tiles: layout.tiles.with(at, { ...tile, ...focus }) };
	}

	async function onpointermove(event: PointerEvent) {
		if (hold?.pointer !== event.pointerId) return;
		if (event.pointerType === 'mouse' && !event.buttons) return onpointercancel(event);
		const [dx, dy] = [event.clientX - hold.x, event.clientY - hold.y];
		if (!hold.isMoved) {
			if (Math.hypot(dx, dy) < DRAG_STARTS) return;
			hold.isMoved = true;
			if (mode === 'slide' && hold.at !== null) earlier = [...earlier, layout];
			else if (hold.ref) {
				learn(hold.ref);
				carried = hold.ref;
			} else hold.moving = stage?.querySelector<HTMLElement>(`[data-place="${hold.at}"]`) ?? null;
		}
		if (mode === 'slide' && hold.at !== null) {
			const unit = BOARD.width / (stage?.querySelector('.sheet')?.clientWidth || BOARD.width);
			slideBy(hold.at, dx * unit, dy * unit);
			hold.x = event.clientX;
			hold.y = event.clientY;
			return;
		}
		if (hold.moving) hold.moving.style.transform = `translate(${dx}px, ${dy}px)`;
		if (hold.ref) {
			if (!ghost) await tick();
			if (ghost) ghost.style.transform = `translate(${event.clientX}px, ${event.clientY}px) translate(-50%, -50%)`;
		}
		const under = placeUnder(event.clientX, event.clientY);
		target = hold && under !== hold.at ? under : null;
	}

	function onpointerup(event: PointerEvent) {
		if (hold?.pointer !== event.pointerId) return;
		const { at, ref, moving, isMoved } = hold;
		const drop = target;
		hold = null;
		target = null;
		carried = null;
		if (!isMoved) return;
		skipClick = true;
		setTimeout(() => (skipClick = false));
		if (mode === 'slide' && at !== null) return save();
		if (drop === null) return void (moving && glide(() => {}, moving));
		clearSelection();
		changeTiles(ref ? putDesign(layout.tiles, drop, ref.id, designs) : swapTiles(layout.tiles, at!, drop), moving);
	}

	function onpointercancel(event: PointerEvent) {
		if (hold?.pointer !== event.pointerId) return;
		if (hold.moving) glide(() => {}, hold.moving);
		if (hold.isMoved && mode === 'slide' && hold.at !== null) save();
		hold = null;
		target = null;
		carried = null;
	}

	const ownsKeys = (element: EventTarget | null) => element instanceof HTMLElement && Boolean(element.closest('input, textarea, dialog'));

	function onkeydown(event: KeyboardEvent) {
		if (ownsKeys(event.target)) return;
		const arrow = ARROWS[event.key];
		if ((event.metaKey || event.ctrlKey) && !event.shiftKey && event.key.toLowerCase() === 'z') undo();
		else if (event.metaKey || event.ctrlKey || event.altKey || selected === null) return;
		else if (event.key === 'Escape') mode === 'select' ? clearSelection() : (mode = 'select');
		else if ((event.key === 'Delete' || event.key === 'Backspace') && picked) setTile(null);
		else if (mode === 'slide' && arrow) {
			if (!event.repeat) earlier = [...earlier, layout];
			slideBy(selected, arrow[0] * KEY_STEP, arrow[1] * KEY_STEP);
			save();
		} else return;
		event.preventDefault();
	}

	async function download() {
		isDrawing = true;
		notice = '';
		try {
			const font = getComputedStyle(stage!).fontFamily;
			const address = URL.createObjectURL(await drawBoard(title, layout, font));
			const link = Object.assign(document.createElement('a'), { href: address, download: `${title.replace(/[^\p{L}\p{N}]+/gu, '-').replace(/^-|-$/g, '') || 'moodboard'}.png` });
			link.click();
			setTimeout(() => URL.revokeObjectURL(address), 10_000);
		} catch {
			notice = 'Couldn’t make the picture. Try again.';
		} finally {
			isDrawing = false;
		}
	}

	const nameOf = (tile: Tile | null, at: number) => `${isDesign(tile) ? designs[tile.ref].title : tile ? `Colour ${tile.colour}` : 'Empty'}, place ${at + 1}`;
	const pick = $derived({ has: (id: string) => onBoard.includes(id), toggle, grab: (event: PointerEvent, ref: RefCard) => !onBoard.includes(ref.id) && grab(event, null, ref) });
</script>

<svelte:head><title>{title} · Sora references</title></svelte:head>
<svelte:window {onkeydown} {onpointermove} {onpointerup} {onpointercancel} onpagehide={() => saver.flush()} onbeforeunload={(event) => saver.hasUnsaved() && event.preventDefault()} />

<SiteShell>
	{#snippet actions()}
		<Button variant="ghost" size="sm" iconOnly ariaLabel="Undo" disabled={!earlier.length} onclick={undo}><Icon icon={Undo2} /></Button>
		<Button variant="ghost" size="sm" iconOnly ariaLabel="Download as a picture" loading={isDrawing} onclick={download}><Icon icon={Download} /></Button>
		<Button variant="ghost" size="sm" iconOnly ariaLabel="Delete moodboard" onclick={() => deleting?.open()}><Icon icon={Trash2} /></Button>
	{/snippet}

	<h1 class="sr-only">{title}</h1>
	<div class="split">
		<section class="stage" bind:this={stage} aria-label="Moodboard">
			<div class="middle">
				<div class="scroll" data-nv-scroll>
					<div class="sheet-size" class:sliding={mode === 'slide'}>
						<BoardSheet {title} {layout} {designs}>
							{#snippet heading()}
								<textarea
									class="outline-none"
									bind:value={title}
									oninput={save}
									onkeydown={(event) => {
										if (event.key !== 'Enter') return;
										event.preventDefault();
										event.currentTarget.blur();
									}}
									rows="1"
									maxlength={LONGEST_BOARD_TITLE}
									aria-label="Title"
									placeholder="Title"
									spellcheck="false"
								></textarea>
							{/snippet}
							{#snippet over(at: number, tile: Tile | null)}
								<button
									type="button"
									class="spot"
									class:target={target === at}
									class:free={!tile}
									aria-pressed={selected === at}
									aria-label={nameOf(tile, at)}
									onclick={() => choose(at)}
									onpointerdown={(event) => grab(event, at)}
								>
									{#if !tile}<Icon icon={Plus} size={18} />{/if}
								</button>
							{/snippet}
						</BoardSheet>
					</div>
				</div>
				<div class="under">
					<div class="templates" role="group" aria-label="Layout">
						{#each TEMPLATES as { key, label, slots } (key)}
							<button type="button" aria-label={label} title={label} aria-pressed={layout.template === key} disabled={slots.length < used} onclick={() => useTemplate(key)}>
								<svg viewBox="0 0 {BOARD.width} {BOARD.height}" aria-hidden="true">
									{#each slots as { x, y, width, height } (`${x}-${y}`)}<rect {x} {y} {width} {height} rx="16" />{/each}
								</svg>
							</button>
						{/each}
					</div>
					<p class="status" role="status">
						{#if status.name === 'failed'}{status.problem} <Button variant="ghost" size="sm" onclick={() => saver.flush()}>Try again</Button>
						{:else if status.name === 'stale'}Someone else changed this board. <Button variant="ghost" size="sm" onclick={() => location.reload()}>Load theirs</Button>
						{:else if notice}{notice}
						{:else}{status.name === 'saving' ? 'Saving…' : 'Saved'}{/if}
					</p>
				</div>
			</div>
			{#if selected !== null}
				<FloatingBar {line}>
					{#if mode === 'swap'}
						<Button variant="ghost" onclick={() => useMode('select')}>Cancel</Button>
					{:else if mode === 'slide'}
						<Button variant="primary" onclick={finish}>Done</Button>
					{:else if isDesign(picked)}
						<Button variant="ghost" iconOnly ariaLabel="Swap with another place" onclick={() => useMode('swap')}><Icon icon={ArrowLeftRight} /></Button>
						<Button variant="ghost" iconOnly ariaLabel="Move the picture inside its place" onclick={() => useMode('slide')}><Icon icon={Move} /></Button>
						<Button variant="ghost" iconOnly ariaLabel="Take off the board" onclick={() => setTile(null)}><Icon icon={X} /></Button>
					{:else}
						{#each swatches as colour (colour)}
							<button type="button" class="swatch" style:background-color={colour} aria-label="Colour {colour}" aria-pressed={picked !== null && picked.colour === colour} onclick={() => setTile({ colour })}></button>
						{/each}
						{#if picked}<Button variant="ghost" iconOnly ariaLabel="Take off the board" onclick={() => setTile(null)}><Icon icon={X} /></Button>{/if}
					{/if}
				</FloatingBar>
			{/if}
		</section>

		<section class="library" class:covered={selected !== null} aria-label="Library">
			<div class="tray" bind:this={tray} data-nv-scroll>
				{#if wall.refs.length}
					<EndlessWall refs={wall.refs} total={wall.total} page={wall.input.page} label="Designs to add" columns={TRAY_COLUMNS} scroller={tray} {pick} />
				{:else}
					<Quiet line="No design fits this." />
				{/if}
			</div>
			<Dock params={page.url.searchParams} input={wall.input} matches={wall} />
		</section>
	</div>
</SiteShell>

{#if carried}
	<img class="ghost" bind:this={ghost} src="/picture/{carried.id}/small" alt="" />
{/if}

<SmallWindow bind:this={leaving} title="Leave without saving?">
	<p>{status.name === 'failed' ? status.problem : 'The last change is not saved.'}</p>
	<Button variant="danger" size="lg" onclick={() => leave()}>Leave</Button>
</SmallWindow>

<SmallWindow bind:this={deleting} title="Delete this moodboard?">
	<form
		method="POST"
		action="?/delete"
		use:enhance={() => {
			mayLeave = true;
			return async ({ result, update }) => {
				mayLeave = result.type === 'redirect';
				await update();
			};
		}}
	>
		<p>It can’t be brought back. The designs stay in the library.</p>
		<Button type="submit" variant="danger" size="lg">Delete</Button>
	</form>
</SmallWindow>

<style>
	.split {
		display: grid;
		min-height: 0;
		flex: 1;
		grid-template-columns: minmax(0, 1fr) 380px;
	}

	.stage,
	.library {
		position: relative;
		display: flex;
		min-width: 0;
		min-height: 0;
		flex-direction: column;
	}

	.stage {
		padding: 8px 12px 24px 24px;
	}

	.middle {
		display: flex;
		width: min(100%, calc((100dvh - 200px) * 16 / 9));
		flex-direction: column;
		gap: 12px;
		margin: auto;
	}

	.scroll {
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		box-shadow: 0 0 0 1px var(--nv-border);
	}

	.tray {
		flex: 1;
		overflow-y: auto;
		padding: 8px 24px calc(104px + env(safe-area-inset-bottom)) 12px;
	}

	textarea {
		display: block;
		width: 100%;
		padding: 0;
		overflow: hidden;
		border: 0;
		background: transparent;
		color: inherit;
		field-sizing: content;
		font: inherit;
		letter-spacing: inherit;
		resize: none;
	}

	textarea::placeholder {
		color: #767676;
	}

	.spot {
		position: absolute;
		inset: 0;
		display: flex;
		width: 100%;
		align-items: center;
		justify-content: center;
		padding: 0;
		border: 0;
		border-radius: inherit;
		background: transparent;
		color: #767676;
		cursor: grab;
		user-select: none;
		-webkit-tap-highlight-color: transparent;
	}

	.free {
		cursor: pointer;
	}

	.spot[aria-pressed='true'] {
		box-shadow: inset 0 0 0 3px var(--nv-accent);
		touch-action: none;
	}

	.spot:focus-visible {
		outline: 0;
		box-shadow: inset 0 0 0 3px var(--nv-accent);
	}

	.target {
		background: color-mix(in oklab, var(--nv-accent) 35%, transparent);
		box-shadow: inset 0 0 0 3px var(--nv-accent);
	}

	.sheet-size :global(.place[style*='translate']) {
		z-index: 2;
		box-shadow: var(--nv-shadow-float);
		cursor: grabbing;
	}

	.sliding .spot[aria-pressed='true'] {
		cursor: move;
	}

	.under {
		display: flex;
		min-height: 44px;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
	}

	.templates {
		display: flex;
		gap: 6px;
	}

	.templates button {
		width: 64px;
		padding: 5px;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
		touch-action: manipulation;
	}

	.templates button[aria-pressed='true'] {
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.templates button:disabled {
		cursor: default;
		opacity: 0.35;
	}

	svg {
		display: block;
		fill: currentcolor;
	}

	.status {
		display: flex;
		align-items: center;
		gap: 4px;
		margin: 0;
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		text-align: end;
	}

	.swatch {
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		padding: 0;
		border: 0;
		border-radius: var(--nv-r-pill);
		box-shadow: inset 0 0 0 1px var(--nv-img-outline);
		cursor: pointer;
	}

	.swatch[aria-pressed='true'] {
		outline: 2px solid var(--nv-accent);
		outline-offset: 2px;
	}

	.ghost {
		position: fixed;
		top: 0;
		left: 0;
		z-index: 50;
		width: 150px;
		max-height: 200px;
		border-radius: var(--nv-r-lg);
		box-shadow: var(--nv-shadow-float);
		object-fit: cover;
		object-position: top;
		pointer-events: none;
	}

	form {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 16px;
		padding: 0 20px 20px;
	}

	form p {
		margin: 0;
		color: var(--nv-text-2);
	}

	@media (max-width: 900px) {
		.split {
			position: relative;
			grid-template: auto minmax(0, 1fr) / minmax(0, 1fr);
		}

		.covered > :global(.place) {
			display: none;
		}

		.stage {
			position: static;
			padding: 8px 0 8px;
		}

		.middle {
			width: 100%;
			gap: 4px;
			margin: 0;
		}

		.scroll {
			overflow-x: auto;
			border-radius: 0;
			scrollbar-width: none;
		}

		.sheet-size {
			min-width: 560px;
		}

		.under {
			padding-inline: 11px 16px;
		}

		.templates {
			gap: 0;
		}

		.templates button {
			width: 52px;
			min-height: 44px;
		}

		.tray {
			padding-inline: 16px;
		}
	}
</style>
