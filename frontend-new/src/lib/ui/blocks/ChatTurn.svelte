<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Copy, CornerDownRight, Paperclip, ThumbsDown, ThumbsUp } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';

	type Props = {
		sender: 'user' | 'assistant';
		agent?: CrewId;
		speaker?: string;
		role?: string;
		elapsed?: string;
		time?: string;
		text: string;
		files?: string[];
		followUps?: string[];
		feedback?: 'up' | 'down' | null;
		onCopy?: () => void;
		onFollowUp?: (text: string) => void;
		children?: Snippet;
	};

	let {
		sender,
		agent = 'koda',
		speaker = 'Koda',
		role = 'Builder',
		elapsed,
		time = '14:04',
		text,
		files = [],
		followUps = [],
		feedback = $bindable<'up' | 'down' | null>(null),
		onCopy,
		onFollowUp,
		children,
	}: Props = $props();
</script>

{#if sender === 'user'}
	<div class="ct-user">
		<div class="ct-bubble">
			{#if files.length > 0}
				<div class="ct-files">
					{#each files as file (file)}
						<span class="ct-file">
							<Icon icon={Paperclip} size={12} />
							<span>{file}</span>
						</span>
					{/each}
				</div>
			{/if}
			<p class="ct-text">{text}</p>
		</div>
		<span class="ct-time">{time}</span>
	</div>
{:else}
	<article class="ct-crew">
		<div class="ct-head">
			<Mascot {agent} size={20} live={false} />
			<span class="ct-speaker">{speaker}</span>
			<span class="ct-role">{role}</span>
			{#if elapsed}
				<span class="ct-elapsed">Worked for {elapsed}</span>
			{/if}
		</div>

		{#if children}
			{@render children()}
		{/if}

		<p class="ct-prose">{text}</p>

		<div class="ct-actions">
			<button type="button" class="ct-icon" aria-label="Copy reply" onclick={() => onCopy?.()}>
				<Icon icon={Copy} size={13} />
			</button>
			<button
				type="button"
				class="ct-icon"
				data-active={feedback === 'up'}
				aria-label="Helpful"
				onclick={() => (feedback = feedback === 'up' ? null : 'up')}
			>
				<Icon icon={ThumbsUp} size={13} />
			</button>
			<button
				type="button"
				class="ct-icon"
				data-active={feedback === 'down'}
				aria-label="Not helpful"
				onclick={() => (feedback = feedback === 'down' ? null : 'down')}
			>
				<Icon icon={ThumbsDown} size={13} />
			</button>
		</div>

		{#if followUps.length > 0}
			<div class="ct-followups">
				{#each followUps as next (next)}
					<button type="button" class="ct-followup" onclick={() => onFollowUp?.(next)}>
						<Icon icon={CornerDownRight} size={13} />
						<span>{next}</span>
					</button>
				{/each}
			</div>
		{/if}
	</article>
{/if}

<style>
	.ct-user {
		display: flex;
		flex-direction: column;
		align-items: flex-end;
		gap: 4px;
		width: 100%;
	}

	.ct-bubble {
		display: flex;
		max-width: 82%;
		flex-direction: column;
		gap: 8px;
		padding: 11px 14px;
		border-radius: 16px 16px 4px 16px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
	}

	.ct-files {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}

	.ct-file {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		padding: 3px 8px;
		border-radius: 7px;
		background: var(--nv-bg);
		font-size: 11.5px;
		color: var(--nv-text-2);
	}

	.ct-text {
		margin: 0;
		font-size: 14px;
		line-height: 1.5;
	}

	.ct-time {
		font-size: 11px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.ct-crew {
		display: flex;
		width: 100%;
		flex-direction: column;
		gap: 10px;
	}

	.ct-head {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.ct-speaker {
		font-size: 13.5px;
		font-weight: 600;
	}

	.ct-role {
		padding: 1px 7px;
		border-radius: 6px;
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 11px;
		font-weight: 500;
	}

	.ct-elapsed {
		margin-inline-start: auto;
		font-size: 11.5px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.ct-prose {
		margin: 0;
		max-width: 65ch;
		font-size: 14.5px;
		line-height: 1.6;
		text-wrap: pretty;
	}

	.ct-actions {
		display: flex;
		align-items: center;
		gap: 4px;
	}

	.ct-icon {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 30px;
		height: 30px;
		border-radius: 7px;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
	}

	.ct-icon[data-active='true'] {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.ct-followups {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.ct-followup {
		display: inline-flex;
		width: fit-content;
		align-items: center;
		gap: 7px;
		padding: 4px 0;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 13px;
		cursor: pointer;
	}
</style>
