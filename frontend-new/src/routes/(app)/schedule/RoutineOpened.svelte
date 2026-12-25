<script lang="ts">
	import type { OpenedRoutine } from '$lib/adapters/api';
	import { approvalFields, dueLabel, entryDetail, fieldLabel, type ApprovalEntry } from '$lib/inbox/feed';
	import { nextRunLabel, runSaid } from '$lib/inbox/routines';
	import { m } from '$lib/paraglide/messages';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Switch from '$lib/ui/primitives/Switch.svelte';

	type Props = {
		opened: OpenedRoutine;
		now: Date;
		language: string;
		busy: boolean;
		approval?: ApprovalEntry;
		answering: boolean;
		onturn: (on: boolean) => void;
		onanswer: (answer: 'approve' | 'deny') => void;
	};

	let { opened, now, language, busy, approval, answering, onturn, onanswer }: Props = $props();

	const routine = $derived(opened.routine);
	const zone = $derived(opened.timezone);
	const runs = $derived(approval ? opened.runs.filter((run) => run.status !== 'waiting') : opened.runs);
	const isOver = $derived(routine.status === 'completed');
</script>

<div class="opened">
	<div class="power">
		<span>{isOver ? m.routine_over() : nextRunLabel(routine, now, zone, language) || m.routine_filter_paused()}</span>
		{#if !isOver}<Switch checked={routine.status === 'active'} label={m.routine_switch({ name: routine.name })} disabled={busy} onchange={onturn} />{/if}
	</div>

	{#if approval}
		<section class="ask" aria-label={m.routine_needs_ok()}>
			<p>{entryDetail(approval, language) || m.routine_needs_ok()}</p>
			<dl>
				{#each approvalFields(approval.input) as field (field.key)}
					<div>
						<dt>{fieldLabel(field.key)}</dt>
						<dd>{field.value}</dd>
					</div>
				{/each}
			</dl>
			<div class="ask-acts">
				<Button disabled={answering} onclick={() => onanswer('deny')}>{m.inbox_decline()}</Button>
				<Button variant="primary" loading={answering} onclick={() => onanswer('approve')}>{m.approval_approve()}</Button>
			</div>
		</section>
	{/if}

	<p class="task">{routine.instruction}</p>

	{#if runs.length}
		<ol>
			{#each runs as run (run.id)}
				<li data-status={run.status}>
					<div class="run-top">
						<span>{dueLabel({ at: run.created_at }, now, zone, language)}</span>
						{#if run.trigger === 'test'}<Badge>{m.routine_run_test()}</Badge>{/if}
					</div>
					<p>{runSaid(run)}</p>
				</li>
			{/each}
		</ol>
	{:else if !approval}
		<p class="none">{m.routine_history_empty()}</p>
	{/if}
	<a href="/chat/{routine.session_id}">{m.routine_open_chat()}</a>
</div>

<style>
	.opened {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	p {
		margin: 0;
		overflow-wrap: anywhere;
		white-space: pre-wrap;
	}

	.power {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		font-size: 13px;
		color: var(--nv-text-2);
		font-variant-numeric: tabular-nums;
	}

	.task {
		font-size: 13px;
		line-height: 20px;
		color: var(--nv-text-2);
	}

	.ask {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 14px;
		border-radius: var(--nv-r-md);
		background: var(--nv-warn-soft);
		font-size: 13px;
		line-height: 19px;
		color: var(--nv-text);
	}

	dl {
		display: flex;
		max-height: 220px;
		flex-direction: column;
		gap: 8px;
		margin: 0;
		overflow-y: auto;
	}

	dl:empty {
		display: none;
	}

	dt {
		font-size: 12px;
		color: var(--nv-text-3);
	}

	dd {
		margin: 0;
		overflow-wrap: anywhere;
		white-space: pre-wrap;
	}

	.ask-acts {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 8px;
	}

	.ask-acts :global(.nv-btn) {
		width: 100%;
	}

	ol {
		display: flex;
		flex-direction: column;
		gap: 14px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.run-top {
		display: flex;
		align-items: center;
		gap: 8px;
		margin-bottom: 4px;
		font-size: 12px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	li p {
		width: fit-content;
		max-width: 100%;
		padding: 8px 12px;
		border-radius: 4px var(--nv-r-md) var(--nv-r-md) var(--nv-r-md);
		background: var(--nv-surface-hover);
		font-size: 13px;
		line-height: 19px;
		color: var(--nv-text);
	}

	[data-status='failed'] p {
		background: var(--nv-danger-soft);
		color: var(--nv-danger);
	}

	[data-status='waiting'] p {
		background: var(--nv-warn-soft);
		color: var(--nv-warn);
	}

	:is([data-status='running'], [data-status='queued']) p {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.none {
		font-size: 13px;
		color: var(--nv-text-3);
	}

	a {
		align-self: flex-start;
		font-size: 13px;
		color: var(--nv-text-2);
	}

	@media (hover: hover) and (pointer: fine) {
		a:hover {
			color: var(--nv-text);
		}
	}

	@media (max-width: 640px) {
		.ask-acts :global(.nv-btn) {
			min-height: 44px;
		}
	}
</style>
