<script lang="ts">
	import { Check, Copy, Ellipsis, Share2, ThumbsDown, ThumbsUp } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	type Props = {
		text: string;
		feedback?: 'liked' | 'disliked' | null;
		onlike?: () => void;
		ondislike?: () => void;
		onshare?: () => void;
		onmore?: () => void;
	};

	let { text, feedback = null, onlike, ondislike, onshare, onmore }: Props = $props();

	let copied = $state(false);
	let copyTimer: ReturnType<typeof setTimeout> | null = null;

	async function copyText() {
		try {
			await navigator.clipboard?.writeText(text);
		} catch {
			return;
		}
		copied = true;
		if (copyTimer) clearTimeout(copyTimer);
		copyTimer = setTimeout(() => {
			copied = false;
			copyTimer = null;
		}, 1800);
	}
</script>

<div role="group" aria-label={m.reply_actions()} class="mca-bar">
	<button
		type="button"
		class="mca-btn"
		aria-label={copied ? m.copy_done() : m.reply_copy()}
		onclick={() => void copyText()}
	>
		<Icon icon={copied ? Check : Copy} size={18} />
	</button>
	{#if onlike}
		<button
			type="button"
			class="mca-btn"
			data-active={feedback === 'liked' ? 'accent' : undefined}
			aria-label={m.reply_like()}
			aria-pressed={feedback === 'liked'}
			onclick={onlike}
		>
			<Icon icon={ThumbsUp} size={18} />
		</button>
	{/if}
	{#if ondislike}
		<button
			type="button"
			class="mca-btn"
			data-active={feedback === 'disliked' ? 'neutral' : undefined}
			aria-label={m.reply_dislike()}
			aria-pressed={feedback === 'disliked'}
			onclick={ondislike}
		>
			<Icon icon={ThumbsDown} size={18} />
		</button>
	{/if}
	{#if onshare}
		<button type="button" class="mca-btn" aria-label={m.reply_share()} onclick={onshare}>
			<Icon icon={Share2} size={18} />
		</button>
	{/if}
	{#if onmore}
		<button type="button" class="mca-btn" aria-label={m.mobile_more()} onclick={onmore}>
			<Icon icon={Ellipsis} size={18} />
		</button>
	{/if}
</div>

<style>
	.mca-bar {
		display: inline-flex;
		align-items: center;
		gap: 2px;
	}

	.mca-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 38px;
		height: 38px;
		border-radius: var(--nv-r-pill);
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	.mca-btn:active {
		background: var(--nv-surface-2);
		transform: scale(0.92);
	}

	@media (hover: hover) and (pointer: fine) {
		.mca-btn:hover {
			background: var(--nv-surface-2);
			color: var(--nv-text);
		}
	}

	.mca-btn[data-active='accent'] {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.mca-btn[data-active='neutral'] {
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}
</style>
