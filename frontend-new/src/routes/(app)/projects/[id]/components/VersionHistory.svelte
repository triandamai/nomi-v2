<script lang="ts">
	import { untrack } from 'svelte';
	import type { Restored } from '$lib/chat/build/undo';
	import { clock, dayLabel } from '$lib/chat/dates';
	import { m } from '$lib/paraglide/messages';
	import { versionTitle, type AppVersion, type VersionList } from '$lib/projects/versions';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';

	type Props = {
		open: boolean;
		load: (before?: number) => Promise<VersionList | null>;
		busy: boolean;
		canChange: boolean;
		language: string;
		timeZone?: string;
		onrestore: (to: number) => Promise<Restored>;
		onclose: () => void;
	};
	let { open = $bindable(false), load, busy, canChange, language, timeZone, onrestore, onclose }: Props = $props();

	let versions = $state.raw<AppVersion[]>([]);
	let more = $state(false);
	let phase = $state<'loading' | 'ready' | 'failed'>('loading');
	let going = $state<number | null>(null);
	let refused = $state<{ version: number; why: Exclude<Restored, 'done'> } | null>(null);

	const WHY: Record<Exclude<Restored, 'done'>, () => string> = {
		building: () => m.undo_busy(),
		no_files: () => m.undo_no_files(),
		failed: () => m.canvas_restore_failed(),
	};

	async function read(before?: number) {
		phase = 'loading';
		const page = await load(before);
		if (!page) return void (phase = 'failed');
		versions = before === undefined ? page.versions : [...versions, ...page.versions];
		more = page.has_more;
		phase = 'ready';
	}

	$effect(() => {
		if (open) untrack(() => void read());
	});

	async function use(version: number) {
		refused = null;
		if (busy) return void (refused = { version, why: 'building' });
		going = version;
		const answer = await onrestore(version);
		going = null;
		if (answer !== 'done') return void (refused = { version, why: answer });
		open = false;
		onclose();
	}

	const when = (at: string) => `${dayLabel(at, language, new Date(), timeZone)}, ${clock(at, timeZone)}`;
</script>

<Dialog bind:open title={m.versions_title()} subtitle={canChange ? m.versions_note() : undefined} {onclose}>
	{#if versions.length > 0}
		<ul class="vh-list">
			{#each versions as one (one.version)}
				{@const title = versionTitle(one)}
				<li class="vh-row" data-current={one.current ? 'true' : undefined}>
					<div class="vh-what">
						<p class="vh-title">{title}</p>
						<p class="vh-meta">
							<span>{m.versions_number({ version: String(one.version) })}</span>
							<span>{when(one.at)}</span>
						</p>
						{#if refused?.version === one.version}<p class="vh-why" role="status">{WHY[refused.why]()}</p>{/if}
					</div>
					{#if one.current}
						<span class="vh-now">{m.versions_now()}</span>
					{:else if !one.restorable}
						<span class="vh-gone">{m.versions_no_files()}</span>
					{:else if canChange}
						<Button size="sm" variant="secondary" ariaLabel={`${m.versions_use()}: ${title}`} loading={going === one.version} disabled={going !== null && going !== one.version} onclick={() => void use(one.version)}>{m.versions_use()}</Button>
					{/if}
				</li>
			{/each}
		</ul>
	{/if}
	{#if phase === 'loading'}
		<div class="vh-wait" aria-busy="true">
			{#each { length: versions.length > 0 ? 1 : 4 } as _, index (index)}
				<div class="vh-wait-row"><Skeleton width="62%" /><Skeleton width="34%" height="12px" /></div>
			{/each}
		</div>
	{:else if phase === 'failed'}
		<div class="vh-end" role="alert">
			<p>{m.versions_failed()}</p>
			<Button size="sm" onclick={() => void read(versions.at(-1)?.version)}>{m.regen_again()}</Button>
		</div>
	{:else if versions.length === 0}
		<p class="vh-empty">{m.versions_empty()}</p>
	{:else if more}
		<div class="vh-end"><Button size="sm" variant="ghost" onclick={() => void read(versions.at(-1)?.version)}>{m.versions_more()}</Button></div>
	{/if}
</Dialog>

<style>
	.vh-list {
		display: flex;
		flex-direction: column;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.vh-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px 16px;
		padding: 12px 0;
	}

	.vh-row + .vh-row {
		border-top: 1px solid var(--nv-border);
	}

	.vh-what {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 2px;
	}

	.vh-title {
		display: -webkit-box;
		overflow: hidden;
		margin: 0;
		font-size: 14px;
		line-height: 1.5;
		color: var(--nv-text);
		overflow-wrap: anywhere;
		-webkit-box-orient: vertical;
		-webkit-line-clamp: 2;
		line-clamp: 2;
	}

	.vh-row[data-current] .vh-title {
		font-weight: 500;
	}

	.vh-meta {
		display: flex;
		flex-wrap: wrap;
		gap: 0 10px;
		margin: 0;
		font-size: 12px;
		line-height: 1.5;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.vh-why {
		margin: 4px 0 0;
		font-size: 12px;
		line-height: 1.5;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.vh-now,
	.vh-gone {
		flex-shrink: 0;
		font-size: 12px;
		line-height: 1.5;
		color: var(--nv-text-3);
	}

	.vh-now {
		color: var(--nv-accent-text);
	}

	.vh-row :global(button) {
		flex-shrink: 0;
	}

	.vh-wait {
		display: flex;
		flex-direction: column;
	}

	.vh-wait-row {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 14px 0;
	}

	.vh-end {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding-top: 12px;
	}

	.vh-end p,
	.vh-empty {
		margin: 0;
		font-size: 14px;
		line-height: 1.5;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	@media (max-width: 640px), (pointer: coarse) {
		.vh-row :global(button),
		.vh-end :global(button) {
			min-height: 44px;
		}
	}

	@media (max-width: 480px) {
		.vh-end :global(button) {
			width: 100%;
		}
	}
</style>
