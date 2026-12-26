<script lang="ts">
	import { Check, Minus, Plus } from '@lucide/svelte';
	import type { PlanExisting, PlanPageItem, PlanParts } from '$lib/adapters/build';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { m } from '$lib/paraglide/messages';
	import PlanLine from './PlanLine.svelte';

	type Plan = { title: string; parts: PlanParts };
	type Props = { title: string; version: number; parts: PlanParts; editable?: boolean; started?: boolean; changed?: ReadonlySet<string>; onedit?: (next: Plan, changed?: string) => void };
	let { title, version, parts, editable = false, started = false, changed = new Set(), onedit }: Props = $props();

	const LONGEST_NAME = 80;
	const LONGEST_TEXT = 1500;

	let whole = $state(false);
	let adding = $state<string | null>(null);

	const folded = $derived(started && !whole);
	const existing = $derived(parts.existing);

	const STATUS: Partial<Record<PlanPageItem['status'], () => string>> = {
		building: m.planpage_building,
		done: m.planpage_done,
		left_out: m.planpage_left_out,
	};

	const mark = (section: string, text: string) => `${section}|${text}`;
	const swapped = <Item,>(list: Item[], index: number, item: Item) => list.map((one, at) => (at === index ? item : one));
	const without = <Item,>(list: Item[], index: number) => list.filter((_, at) => at !== index);

	function put(change: Partial<PlanParts>, key?: string) {
		adding = null;
		onedit?.({ title, parts: { ...parts, ...change } }, key);
	}

	const putExisting = (change: Partial<PlanExisting>, key?: string) => existing && put({ existing: { ...existing, ...change } }, key);

	function inkOn(color: string) {
		const hex = color.length === 4 ? [...color.slice(1)].map((one) => one + one).join('') : color.slice(1);
		const [r, g, b] = [0, 2, 4].map((at) => parseInt(hex.slice(at, at + 2), 16) / 255).map((one) => (one <= 0.03928 ? one / 12.92 : ((one + 0.055) / 1.055) ** 2.4));
		return 0.2126 * r + 0.7152 * g + 0.0722 * b > 0.4 ? '#111111' : '#ffffff';
	}
</script>

{#snippet heading(text: string)}<h4 class="pp-head">{text}</h4>{/snippet}

{#snippet one(name: string, text: string, max: number, save: (text: string) => void)}
	{#if text}
		<section class="pp-part">
			{@render heading(name)}
			<PlanLine {text} label={name} {max} {editable} changed={changed.has(mark(name, text))} onsave={(next) => save(next.text)} />
		</section>
	{/if}
{/snippet}

{#snippet many(name: string, lines: string[], save: (lines: string[], key?: string) => void)}
	{#if lines.length > 0}
		<section class="pp-part">
			{@render heading(name)}
			<ul class="pp-list">
				{#each lines as line, index (line)}
					<li>
						<PlanLine
							text={line}
							label={name}
							{editable}
							changed={changed.has(mark(name, line))}
							onsave={({ text }) => save(swapped(lines, index, text), mark(name, text))}
							onremove={() => save(without(lines, index))}
						/>
					</li>
				{/each}
				{#if adding === name}
					<li><PlanLine text="" label={name} editing oncancel={() => (adding = null)} onsave={({ text }) => save([...lines, text], mark(name, text))} /></li>
				{/if}
			</ul>
			{@render add(name, m.planpage_add_line())}
		</section>
	{/if}
{/snippet}

{#snippet add(name: string, label: string)}
	{#if editable && adding !== name}
		<button type="button" class="pp-add" onclick={() => (adding = name)}><Icon icon={Plus} size={13} /><span>{label}</span></button>
	{/if}
{/snippet}

{#snippet pages()}
	{#if parts.pages.length > 0 || (editable && !existing)}
		<section class="pp-part">
			{@render heading(m.planpage_pages())}
			<ul class="pp-list">
				{#each parts.pages as page, index (page.id || page.name)}
					{@const status = STATUS[page.status]}
					<li class="pp-page" data-status={page.status}>
						{#if started}
							<span class="pp-mark" aria-hidden="true">
								{#if page.status === 'done'}<Icon icon={Check} size={12} />{:else if page.status === 'left_out'}<Icon icon={Minus} size={12} />{/if}
							</span>
						{/if}
						<div class="pp-page-words">
							<PlanLine
								text={page.name}
								detail={page.status === 'left_out' && page.why ? page.why : page.detail}
								label={m.planpage_page_name()}
								detailLabel={m.planpage_page_detail()}
								max={LONGEST_NAME}
								tone="item"
								{editable}
								changed={changed.has(mark('pages', page.name))}
								onsave={({ text, detail }) => put({ pages: swapped(parts.pages, index, { ...page, name: text, detail }) }, mark('pages', text))}
								onremove={parts.pages.length > 1 || existing?.changes.length ? () => put({ pages: without(parts.pages, index) }) : undefined}
							/>
						</div>
						{#if started && status}<span class="sr-only">{status()}</span>{/if}
					</li>
				{/each}
				{#if adding === 'pages'}
					<li>
						<PlanLine
							text=""
							label={m.planpage_page_name()}
							detailLabel={m.planpage_page_detail()}
							max={LONGEST_NAME}
							editing
							oncancel={() => (adding = null)}
							onsave={({ text, detail }) => put({ pages: [...parts.pages, { id: '', name: text, detail, status: 'todo', why: null }] }, mark('pages', text))}
						/>
					</li>
				{/if}
			</ul>
			{@render add('pages', m.planpage_add_page())}
		</section>
	{/if}
{/snippet}

{#snippet look()}
	{#if parts.look}
		{@const shown = parts.look}
		{@const main = shown.colors[0]}
		<section class="pp-part">
			{@render heading(m.planpage_look())}
			{#if shown.summary}
				<PlanLine text={shown.summary} label={m.planpage_look()} {editable} changed={changed.has(mark('look', shown.summary))} onsave={({ text }) => put({ look: { ...shown, summary: text } }, mark('look', text))} />
			{/if}
			{#if shown.colors.length > 0}
				<div class="pp-look">
					{#each shown.colors as color, index (index)}
						<span class="pp-swatch" style:background={color}>
							{#if editable}
								<input
									type="color"
									value={color}
									aria-label={m.planpage_color({ number: String(index + 1) })}
									onchange={(event) => put({ look: { ...shown, colors: swapped(shown.colors, index, event.currentTarget.value) } })}
								/>
							{/if}
						</span>
					{/each}
					<span class="pp-sample" style:background={main} style:color={inkOn(main)} aria-hidden="true">{m.planpage_sample()}</span>
				</div>
			{/if}
			{#if shown.font}
				<PlanLine text={shown.font} label={m.planpage_font()} max={LONGEST_NAME} {editable} changed={changed.has(mark('look', shown.font))} onsave={({ text }) => put({ look: { ...shown, font: text } }, mark('look', text))} />
			{/if}
		</section>
	{/if}
{/snippet}

<div class="pp-root">
	<header class="pp-top">
		<PlanLine text={title} label={m.planpage_label()} max={LONGEST_NAME} tone="title" {editable} changed={changed.has(mark('title', title))} onsave={({ text }) => onedit?.({ title: text, parts }, mark('title', text))} />
		{#if version > 1}<span class="pp-version">{m.planpage_version({ version: String(version) })}</span>{/if}
	</header>

	{#if !folded}{@render one(m.planpage_for(), parts.purpose, 300, (purpose) => put({ purpose }, mark(m.planpage_for(), purpose)))}{/if}
	{#if existing}
		{@render many(m.planpage_changes(), existing.changes, (changes, key) => putExisting({ changes }, key))}
		{#if !folded}
			{@render many(m.planpage_stays(), existing.stays, (stays, key) => putExisting({ stays }, key))}
			{@render one(m.planpage_existing_data(), existing.data, LONGEST_TEXT, (data) => putExisting({ data }, mark(m.planpage_existing_data(), data)))}
		{/if}
	{/if}
	{@render pages()}
	{#if !folded}
		{@render one(m.planpage_data(), parts.data, LONGEST_TEXT, (data) => put({ data }, mark(m.planpage_data(), data)))}
		{@render look()}
		{@render many(m.planpage_not_included(), parts.not_included, (not_included, key) => put({ not_included }, key))}
		{@render many(m.planpage_assumed(), parts.assumed, (assumed, key) => put({ assumed }, key))}
		{#if parts.technical}
			<details class="pp-part pp-technical">
				<summary>{m.planpage_technical()}</summary>
				<PlanLine text={parts.technical} label={m.planpage_technical()} max={LONGEST_TEXT} {editable} changed={changed.has(mark('technical', parts.technical))} onsave={({ text }) => put({ technical: text }, mark('technical', text))} />
			</details>
		{/if}
	{/if}
	{#if started}
		<button type="button" class="pp-add" aria-expanded={whole} onclick={() => (whole = !whole)}>{whole ? m.planpage_less() : m.planpage_whole()}</button>
	{/if}
</div>

<style>
	.pp-root {
		display: flex;
		width: 100%;
		min-width: 0;
		flex-direction: column;
		gap: 20px;
	}

	.pp-top {
		display: flex;
		flex-direction: column;
	}

	.pp-version {
		font-size: 12px;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.pp-part {
		display: flex;
		min-width: 0;
		flex-direction: column;
		align-items: stretch;
		gap: 2px;
	}

	.pp-head,
	.pp-technical summary {
		margin: 0;
		font-size: 12px;
		font-weight: 500;
		line-height: 1.5;
		color: var(--nv-text-3);
	}

	.pp-technical {
		display: block;
	}

	.pp-technical summary {
		width: fit-content;
		padding-block: 8px;
		cursor: pointer;
	}

	.pp-list {
		display: flex;
		flex-direction: column;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.pp-page {
		display: flex;
		gap: 10px;
	}

	.pp-page-words {
		min-width: 0;
		flex: 1;
	}

	.pp-mark {
		display: inline-flex;
		width: 18px;
		height: 18px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		margin-top: 6px;
		border: 1.5px solid var(--nv-border-strong);
		border-radius: 50%;
		color: var(--nv-text-3);
	}

	.pp-page[data-status='done'] .pp-mark {
		border-color: transparent;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	.pp-page[data-status='building'] .pp-mark {
		border-color: var(--nv-accent);
		background: radial-gradient(circle, var(--nv-accent) 0 3px, transparent 3.5px);
	}

	.pp-page[data-status='left_out'] {
		color: var(--nv-text-2);
	}

	.pp-add {
		display: inline-flex;
		width: fit-content;
		min-height: 32px;
		align-items: center;
		gap: 6px;
		margin-inline-start: -8px;
		padding: 0 8px;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-2);
		font: inherit;
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
		touch-action: manipulation;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.pp-add:active {
		transform: scale(0.97);
	}

	.pp-look {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
		padding-block: 6px;
	}

	.pp-swatch {
		position: relative;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		border-radius: var(--nv-r-sm);
		box-shadow: inset 0 0 0 1px color-mix(in oklab, var(--nv-text) 16%, transparent);
	}

	.pp-swatch input {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		cursor: pointer;
		opacity: 0;
	}

	.pp-swatch:focus-within {
		outline: 2px solid var(--nv-accent);
		outline-offset: 2px;
	}

	.pp-sample {
		display: inline-flex;
		min-height: 32px;
		align-items: center;
		margin-inline-start: 4px;
		padding: 0 14px;
		border-radius: var(--nv-r-sm);
		font-size: 12px;
		font-weight: 500;
	}

	@media (hover: hover) and (pointer: fine) {
		.pp-add:hover {
			background: var(--nv-surface-2);
			color: var(--nv-text);
		}
	}

	@media (max-width: 640px), (pointer: coarse) {
		.pp-add,
		.pp-technical summary {
			min-height: 44px;
			line-height: 28px;
		}

		.pp-swatch {
			width: 44px;
			height: 44px;
		}

		.pp-sample {
			min-height: 44px;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.pp-add {
			transition: none;
		}
	}
</style>
