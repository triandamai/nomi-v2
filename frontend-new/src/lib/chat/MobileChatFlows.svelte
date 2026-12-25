<script lang="ts">
	import { Play } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import { replyBlocks, type ReplyBlock } from '$lib/adapters/blocks';
	import { ownerList } from '$lib/adapters/phoneChat';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import type { ThreadEntry } from './thread';
	import type { PhoneFlows } from './phoneFlows.svelte';

	type Props = {
		flows: PhoneFlows;
		entries: ThreadEntry[];
		language: string;
		working: boolean;
		onsend: (text: string) => void;
		onfocus: () => void;
	};

	let { flows, entries, language, working, onsend, onfocus }: Props = $props();

	const id = $props.id();
	let runGroup = $state<HTMLDivElement>();
	let announcement = $state('');
	let runChosen = $state(0);

	type Found<K extends ReplyBlock['kind']> = { block: Extract<ReplyBlock, { kind: K }>; messageId: string };
	const latest = $derived(
		entries.filter((entry): entry is Extract<ThreadEntry, { type: 'reply' }> => entry.type === 'reply' && entry.latest && !entry.failure),
	);

	function find<K extends ReplyBlock['kind']>(kind: K): Found<K> | null {
		for (const message of latest.flatMap((entry) => [entry.message, ...entry.cards]).reverse()) {
			const block = replyBlocks(message, { language }).find((one): one is Extract<ReplyBlock, { kind: K }> => one.kind === kind);
			if (block) return { block, messageId: message.id };
		}
		return null;
	}

	const planned = $derived.by(() => {
		const found = find('plan');
		const seen = found ? flows.plans[found.messageId] : undefined;
		return found && seen?.state === 'proposed' && !flows.ran[found.messageId] ? { ...found, seen } : null;
	});

	const RUN = $derived([
		{ title: m.phone_run_option_run(), detail: undefined, recommended: true },
		{ title: m.phone_run_option_research(), detail: m.phone_run_option_research_detail(), recommended: false },
		{ title: m.phone_run_option_keep(), detail: m.phone_run_option_keep_detail(), recommended: false },
	]);

	$effect(() => {
		if (!flows.runOpen) return;
		runChosen = Math.max(0, RUN.findIndex((option) => option.recommended));
		requestAnimationFrame(() => runGroup?.querySelector<HTMLInputElement>('input:checked')?.focus());
	});

	function runPlan(index: number) {
		if (!planned) return;
		flows.runOpen = false;
		if (index === 2) {
			flows.notice = m.phone_plan_changing({ version: String(planned.seen.version) });
		} else {
			flows.ran = { ...flows.ran, [planned.messageId]: true };
			onsend(RUN[index].title);
			announcement = m.phone_run_sent();
		}
		onfocus();
	}
</script>

<p class="sr-only" aria-live="polite">{announcement}</p>

{#if planned && !flows.notice && !working}
	{@const plan = planned.seen}
	<div class="mcf-bar-wrap">
		<div class="mcf-bar" role="status">
			<span class="mcf-bar-label">
				{plan.version > 1 ? m.phone_plan_ready_version({ version: String(plan.version) }) : m.phone_plan_ready()}
			</span>
			<button
				type="button"
				class="mcf-bar-btn"
				onclick={() => (flows.runOpen = true)}
			>
				{m.phone_plan_review_run()}
			</button>
		</div>
	</div>
{/if}

{#if planned}
	<Dialog
		open={flows.runOpen}
		title={m.phone_run_title()}
		subtitle={m.phone_plan_steps_owners({ count: String(planned.seen.steps), owners: ownerList(planned.seen.owners) })}
		onclose={() => (flows.runOpen = false)}
	>
		<div class="mcf-body">
			<div bind:this={runGroup} role="radiogroup" aria-label={m.phone_run_title()} class="mcf-options">
				{#each RUN as option, index (index)}
					{@const checked = runChosen === index}
					<label class="mcf-opt" data-checked={checked ? 'true' : undefined}>
						<span class="mcf-opt-num" aria-hidden="true">{index + 1}</span>
						<span class="mcf-opt-copy">
							<span class="mcf-opt-title">{option.title}</span>
							{#if option.detail}<span class="mcf-opt-detail">{option.detail}</span>{/if}
							{#if option.recommended}
								<span class="mcf-opt-badge"><Badge tone="accent">{m.choice_recommended()}</Badge></span>
							{/if}
						</span>
						<input
							type="radio"
							name="{id}-run"
							{checked}
							onchange={() => (runChosen = index)}
							class="sr-only"
						/>
						<span class="mcf-radio" data-checked={checked ? 'true' : undefined} aria-hidden="true"></span>
					</label>
				{/each}
			</div>
			<div class="mcf-actions">
				<Button variant="secondary" onclick={() => (flows.runOpen = false)}>
					{m.phone_run_not_now()}
				</Button>
				<Button variant="primary" onclick={() => runPlan(runChosen)}>
					<Icon icon={Play} size={14} />
					<span>{m.phone_run_run()}</span>
				</Button>
			</div>
		</div>
	</Dialog>
{/if}

<style>
	.mcf-bar-wrap {
		padding: 0 12px 6px;
	}

	.mcf-bar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding: 8px 10px 8px 14px;
		border-radius: 16px;
		border: 1px solid color-mix(in oklab, var(--nv-accent) 34%, var(--nv-border));
		background: color-mix(in oklab, var(--nv-surface) 92%, transparent);
		backdrop-filter: blur(14px);
		-webkit-backdrop-filter: blur(14px);
		box-shadow: var(--nv-shadow-sm);
	}

	.mcf-bar-label {
		min-width: 0;
		flex: 1;
		font-size: 13px;
		font-weight: 500;
		color: var(--nv-text);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.mcf-bar-btn {
		flex-shrink: 0;
		min-height: 34px;
		padding: 0 14px;
		border-radius: 999px;
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 13px;
		font-weight: 600;
		cursor: pointer;
		touch-action: manipulation;
		-webkit-tap-highlight-color: transparent;
		transition: transform var(--nv-dur-fast) ease, opacity var(--nv-dur-fast) ease;
	}

	.mcf-bar-btn:active {
		transform: scale(0.95);
	}

	.mcf-body {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.mcf-options {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.mcf-opt {
		display: flex;
		width: 100%;
		align-items: center;
		gap: 12px;
		padding: 12px 14px;
		border-radius: 14px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
		text-align: left;
		cursor: pointer;
		touch-action: manipulation;
		-webkit-tap-highlight-color: transparent;
		transition: border-color var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease;
	}

	.mcf-opt[data-checked='true'] {
		border-color: var(--nv-accent);
		background: color-mix(in oklab, var(--nv-accent) 9%, var(--nv-surface));
	}

	.mcf-opt-num {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		border-radius: 999px;
		background: var(--nv-surface-2);
		font-family: var(--nv-font-mono);
		font-size: 11px;
		font-weight: 600;
		color: var(--nv-text-2);
		flex-shrink: 0;
	}

	.mcf-opt-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.mcf-opt-title {
		font-size: 14.5px;
		font-weight: 500;
		line-height: 1.35;
		color: inherit;
	}

	.mcf-opt-detail {
		font-size: 12.5px;
		line-height: 1.4;
		color: var(--nv-text-3);
	}

	.mcf-opt-badge {
		margin-top: 2px;
		align-self: flex-start;
	}

	.mcf-radio {
		width: 20px;
		height: 20px;
		border-radius: 999px;
		border: 2px solid var(--nv-border-strong);
		flex-shrink: 0;
		position: relative;
	}

	.mcf-radio[data-checked='true'] {
		border-color: var(--nv-accent);
	}

	.mcf-radio[data-checked='true']::after {
		content: '';
		position: absolute;
		inset: 3px;
		border-radius: 999px;
		background: var(--nv-accent);
	}

	.mcf-actions {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 8px;
		padding-top: 4px;
	}

	.mcf-actions :global(.nv-btn) {
		width: 100%;
		min-height: 44px;
	}
</style>
