<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Check, Copy, CornerDownRight, Paperclip, ThumbsDown, ThumbsUp } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Prose from '../primitives/Prose.svelte';

	export type ChatTurnAuthor = {
		name: string;
		initials: string;
		tone?: 'teal' | 'orange' | 'plain';
	};

	type Props = {
		sender: 'user' | 'assistant';
		agent?: CrewId;
		speaker?: string;
		role?: string;
		elapsed?: string;
		time?: string;
		text?: string;
		html?: string;
		body?: Snippet;
		author?: ChatTurnAuthor;
		to?: string;
		files?: string[];
		followUps?: string[];
		feedback?: 'up' | 'down' | null;
		onCopy?: () => void;
		onFollowUp?: (text: string) => void;
		children?: Snippet;
		class?: string;
	};

	let {
		sender,
		agent = 'koda',
		speaker = 'Koda',
		role = 'Builder',
		elapsed,
		time = '14:04',
		text = '',
		html,
		body,
		author,
		to,
		files = [],
		followUps = [],
		feedback = $bindable<'up' | 'down' | null>(null),
		onCopy,
		onFollowUp,
		children,
		class: className = '',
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

{#if sender === 'user' && author}
	<article class={`ct-peer ${className}`.trim()} data-author-tone={author.tone ?? 'plain'}>
		<span class="ct-avatar" data-tone={author.tone ?? 'plain'} aria-hidden="true">
			{author.initials}
		</span>
		<div class="ct-peer-body">
			<div class="ct-peer-head">
				<span class="ct-peer-name" data-tone={author.tone ?? 'plain'}>{author.name}</span>
				{#if to}
					<span class="ct-peer-to">to {to}</span>
				{/if}
				<span class="ct-time">{time}</span>
			</div>
			<div class="ct-peer-bubble" data-tone={author.tone ?? 'plain'}>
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
				{#if body}
					{@render body()}
				{:else if html}
					<Prose {html} />
				{:else if text}
					<p class="ct-text">{text}</p>
				{/if}
			</div>
		</div>
	</article>
{:else if sender === 'user'}
	<div class={`ct-user ${className}`.trim()}>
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
			{#if body}
				{@render body()}
			{:else if html}
				<Prose {html} />
			{:else if text}
				<p class="ct-text">{text}</p>
			{/if}
		</div>
		<span class="ct-time">{time}</span>
	</div>
{:else}
	<article class={`ct-crew ${className}`.trim()}>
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

		{#if body}
			{@render body()}
		{:else if html}
			<Prose {html} />
		{:else if text}
			<p class="ct-prose">{text}</p>
		{/if}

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
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		align-items: flex-end;
		gap: 4px;
		width: 100%;
		min-width: 0;
	}

	.ct-bubble {
		display: flex;
		max-width: 82%;
		min-width: 0;
		flex-direction: column;
		gap: 8px;
		padding: 11px 14px;
		border-radius: 16px 16px 4px 16px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
	}

	.ct-peer {
		container-type: inline-size;
		display: flex;
		width: 100%;
		min-width: 0;
		align-items: flex-start;
		gap: 10px;
	}

	.ct-avatar {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		flex-shrink: 0;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		font-variant-numeric: tabular-nums;
	}

	.ct-avatar[data-tone='teal'] {
		border-color: color-mix(in oklab, var(--nv-accent) 45%, transparent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.ct-avatar[data-tone='orange'] {
		border-color: color-mix(in oklab, var(--nv-warn) 45%, transparent);
		background: var(--nv-warn-soft);
		color: var(--nv-warn);
	}

	.ct-peer-body {
		display: flex;
		flex: 1;
		min-width: 0;
		flex-direction: column;
		gap: 4px;
	}

	.ct-peer-head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px;
	}

	.ct-peer-name {
		font-size: var(--nv-text-control);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.ct-peer-name[data-tone='teal'] {
		color: var(--nv-accent-text);
	}

	.ct-peer-name[data-tone='orange'] {
		color: var(--nv-warn);
	}

	.ct-peer-to {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.ct-peer-bubble {
		display: flex;
		flex-direction: column;
		gap: 8px;
		min-width: 0;
		padding: 10px 14px;
		border-radius: 4px 16px 16px 16px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.ct-peer-bubble[data-tone='teal'] {
		border-color: color-mix(in oklab, var(--nv-accent) 30%, var(--nv-border));
		background: var(--nv-accent-soft);
	}

	.ct-peer-bubble[data-tone='orange'] {
		border-color: color-mix(in oklab, var(--nv-warn) 30%, var(--nv-border));
		background: var(--nv-warn-soft);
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
		border-radius: var(--nv-r-xs);
		background: var(--nv-bg);
		font-size: var(--nv-text-meta);
		color: var(--nv-text-2);
	}

	.ct-text {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.5;
		color: var(--nv-text);
		overflow-wrap: anywhere;
	}

	.ct-time {
		font-size: var(--nv-text-meta);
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
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}

	.ct-speaker {
		font-size: var(--nv-text-control);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.ct-role {
		padding: 1px 7px;
		border-radius: var(--nv-r-xs);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-weight: 500;
	}

	.ct-elapsed {
		margin-inline-start: auto;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.ct-prose {
		margin: 0;
		max-width: 65ch;
		font-size: var(--nv-text-body);
		line-height: 1.6;
		color: var(--nv-text);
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
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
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
		transition:
			opacity var(--nv-dur-base) var(--nv-ease-out),
			transform var(--nv-dur-base) var(--nv-ease-out),
			filter var(--nv-dur-base) var(--nv-ease-out);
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
		font-size: var(--nv-text-control);
		text-align: start;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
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
		.ct-bubble {
			max-width: 92%;
		}

		.ct-followup {
			min-height: 44px;
			width: 100%;
			padding: 8px 10px;
			border: 1px solid var(--nv-border);
			border-radius: var(--nv-r-md);
			background: var(--nv-surface);
		}
	}
</style>
