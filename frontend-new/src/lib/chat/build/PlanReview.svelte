<script lang="ts">
	import { planParts, type PlanParts } from '$lib/adapters/build';
	import { callJson, type CallResult } from '$lib/chat/client';
	import { m } from '$lib/paraglide/messages';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import PlanPage from './PlanPage.svelte';

	type Plan = { title: string; version: number; parts: PlanParts };
	type Props = Plan & {
		api: string;
		started: boolean;
		newest: boolean;
		canChange: boolean;
		phone?: boolean;
		onreload: () => unknown;
		onbuilt: () => void;
	};
	let { api, title, version, parts, started, newest, canChange, phone = false, onreload, onbuilt }: Props = $props();

	let saved = $state.raw<Plan | null>(null);
	let wanted = $state.raw<Omit<Plan, 'version'> | null>(null);
	let changed = $state.raw<ReadonlySet<string>>(new Set());
	let notice = $state<string | null>(null);
	let begun = $state(false);
	let starting = $state(false);
	let forLater = $state(false);
	let sheet = $state(false);
	let saving: Promise<boolean> = Promise.resolve(true);

	const base = $derived<Plan>(saved && saved.version > version ? saved : { title, version, parts });
	const shown = $derived<Plan>(wanted ? { ...wanted, version: base.version } : base);
	const underway = $derived(started || begun);
	const editable = $derived(canChange && newest && !underway && !starting);
	const count = $derived(shown.parts.pages.length);

	type PlanMessage = { content_blocks?: Record<string, unknown>[] | null };

	function savedPlan(message: PlanMessage): Plan | null {
		const block = message.content_blocks?.find((one) => one.kind === 'plan');
		const next = planParts(block?.parts);
		return block && next ? { title: String(block.title), version: Number(block.version), parts: next } : null;
	}

	function refused(result: Extract<CallResult<unknown>, { ok: false }>, words: string) {
		wanted = null;
		notice = result.status === 409 ? m.planpage_newer() : words;
		if (result.status === 409) {
			saved = null;
			void onreload();
		}
	}

	async function save(next: Omit<Plan, 'version'>): Promise<boolean> {
		const result = await callJson<PlanMessage>(`${api}/plan`, { method: 'PATCH', body: { version: base.version, ...next } });
		if (!result.ok) {
			refused(result, m.planpage_save_failed());
			return false;
		}
		saved = savedPlan(result.data);
		if (wanted === next) wanted = null;
		return true;
	}

	function onedit(next: Omit<Plan, 'version'>, key?: string) {
		notice = null;
		wanted = next;
		if (key) changed = new Set([...changed, key]);
		saving = saving.then(() => save(next));
	}

	async function build() {
		if (starting || underway) return;
		starting = true;
		notice = null;
		const kept = await saving;
		saving = Promise.resolve(true);
		if (!kept && notice) return void (starting = false);
		const result = await callJson(`${api}/plan/build`, { method: 'POST', body: { version: base.version } });
		starting = false;
		if (!result.ok) return refused(result, m.planpage_build_failed());
		begun = true;
		sheet = false;
		onbuilt();
	}
</script>

{#snippet thePage()}
	<PlanPage title={shown.title} version={shown.version} parts={shown.parts} {editable} started={underway} {changed} {onedit} />
{/snippet}

{#snippet said()}
	<p class="pr-notice" role="status" data-empty={notice ? undefined : 'true'}>{notice ?? ''}</p>
{/snippet}

{#snippet buildButton(size: 'md' | 'lg')}
	<Button variant="primary" {size} width={size === 'lg' ? 'full' : undefined} loading={starting} onclick={() => void build()}>{m.planpage_build()}</Button>
{/snippet}

{#if !newest}
	<p class="pr-old">{m.planpage_old({ version: String(shown.version) })}</p>
{:else if forLater && !underway}
	<div class="pr-card pr-short">
		<div class="pr-words">
			<span class="pr-title">{shown.title}</span>
			<span class="pr-meta">{m.planpage_later_note()}</span>
		</div>
		<Button variant="secondary" size="sm" onclick={() => (forLater = false)}>{m.planpage_open()}</Button>
	</div>
{:else if phone && !underway}
	<div class="pr-card">
		<div class="pr-words">
			<span class="pr-title">{shown.title}</span>
			{#if count > 0}<span class="pr-meta">{count === 1 ? m.planpage_count_one() : m.planpage_count({ count: String(count) })}</span>{/if}
		</div>
		{#if !sheet}{@render said()}{/if}
		<div class="pr-stack">
			{#if canChange}{@render buildButton('lg')}{/if}
			<Button variant="secondary" size="lg" width="full" onclick={() => (sheet = true)}>{m.planpage_open()}</Button>
		</div>
	</div>
	<Dialog bind:open={sheet} title={m.planpage_label()} size="lg" footer={canChange ? sheetFoot : undefined}>
		{@render thePage()}
	</Dialog>
{:else}
	<section class="pr-card" aria-label={m.planpage_label()}>
		{@render thePage()}
		{@render said()}
		{#if canChange && !underway}
			<div class="pr-actions">
				{@render buildButton('md')}
				<Button variant="ghost" onclick={() => (forLater = true)}>{m.planpage_later()}</Button>
			</div>
		{/if}
	</section>
{/if}

{#snippet sheetFoot()}
	<div class="pr-stack">
		{@render said()}
		{@render buildButton('lg')}
	</div>
{/snippet}

<style>
	.pr-card {
		container-type: inline-size;
		display: flex;
		width: 100%;
		min-width: 0;
		flex-direction: column;
		gap: 16px;
		padding: 16px 18px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
	}

	.pr-short {
		flex-direction: row;
		align-items: center;
		justify-content: space-between;
	}

	.pr-words {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 2px;
	}

	.pr-title {
		font-size: 14px;
		font-weight: 500;
		line-height: 1.4;
		color: var(--nv-text);
		overflow-wrap: anywhere;
	}

	.pr-meta,
	.pr-old {
		font-size: 12px;
		line-height: 1.5;
		color: var(--nv-text-3);
	}

	.pr-old {
		margin: 0;
	}

	.pr-notice {
		margin: 0;
		font-size: 12px;
		line-height: 1.5;
		color: var(--nv-warn);
		text-wrap: pretty;
	}

	.pr-notice[data-empty] {
		position: absolute;
	}

	.pr-actions {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.pr-stack {
		display: flex;
		width: 100%;
		flex-direction: column;
		gap: 8px;
	}

	@container (max-width: 300px) {
		.pr-actions {
			flex-direction: column;
			align-items: stretch;
		}
	}
</style>
