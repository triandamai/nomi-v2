<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Check, Copy, CornerDownRight, Paperclip, ThumbsDown, ThumbsUp } from '@lucide/svelte';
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

	let copied = $state(false);
	let copyTimer: ReturnType<typeof setTimeout> | undefined;

	function triggerCopy() {
		copied = true;
		onCopy?.();
		clearTimeout(copyTimer);
		copyTimer = setTimeout(() => {
			copied = false;
		}, 1600);
	}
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
			<Mascot {agent} size={20} live />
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
			<button
				type="button"
				class="ct-icon"
				data-copied={copied ? 'true' : undefined}
				aria-label={copied ? 'Copied' : 'Copy reply'}
				onclick={triggerCopy}
			>
				<span class="ct-swap-wrap" aria-hidden="true">
					<span class="ct-swap-icon" data-shown={!copied ? 'true' : 'false'}>
						<Icon icon={Copy} size={13} />
					</span>
					<span class="ct-swap-icon" data-shown={copied ? 'true' : 'false'}>
						<Icon icon={Check} size={13} />
					</span>
				</span>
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
		overflow-wrap: anywhere;
	}

	.ct-time {
		font-size: 11px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.ct-crew {
		container-type: inline-size;
		display: flex;
		width: 100%;
		min-width: 0;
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
		overflow-wrap: anywhere;
	}

	.ct-actions {
		display: flex;
		align-items: center;
		gap: 4px;
	}

	.ct-icon {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		border-radius: var(--nv-r-sm);
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ct-icon::after {
		position: absolute;
		inset: -6px;
		content: '';
	}

	.ct-icon:active {
		transform: scale(0.94);
	}

	@media (hover: hover) and (pointer: fine) {
		.ct-icon:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.ct-icon[data-active='true'],
	.ct-icon[data-copied='true'] {
		background: var(--nv-surface-hover);
		color: var(--nv-accent-text);
	}

	.ct-swap-wrap {
		display: grid;
		place-items: center;
		width: 14px;
		height: 14px;
	}

	.ct-swap-icon {
		grid-area: 1 / 1;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		transition: opacity var(--nv-dur-base) var(--nv-ease-out), transform var(--nv-dur-base) var(--nv-ease-out), filter var(--nv-dur-base) var(--nv-ease-out);
	}

	.ct-swap-icon[data-shown='false'] {
		opacity: 0;
		transform: scale(0.5);
		filter: blur(3px);
		pointer-events: none;
	}

	.ct-swap-icon[data-shown='true'] {
		opacity: 1;
		transform: scale(1);
		filter: blur(0);
	}

	@media (prefers-reduced-motion: reduce) {
		.ct-swap-icon {
			transition: opacity var(--nv-dur-fast) ease;
			transform: none;
			filter: none;
		}
	}

	.ct-followups {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.ct-followup {
		display: inline-flex;
		width: fit-content;
		max-width: 100%;
		min-height: 36px;
		align-items: center;
		gap: 7px;
		padding: 4px 8px 4px 0;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-2);
		font-size: 13px;
		text-align: start;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ct-followup:active {
		transform: scale(0.98);
	}

	@media (hover: hover) and (pointer: fine) {
		.ct-followup:hover {
			color: var(--nv-text);
		}
	}

	@container (max-width: 440px) {
		.ct-followup {
			min-height: 44px;
			width: 100%;
			padding: 8px 10px;
			border: 1px solid var(--nv-border);
			background: var(--nv-surface);
		}
	}
</style>
