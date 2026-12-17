<script lang="ts">
	import type { Snippet } from 'svelte';
	import { CircleAlert, Download, FileText, LoaderCircle, RotateCcw, X } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';

	type Props = {
		name: string;
		meta: string;
		status: 'loading' | 'ready' | 'error';
		step?: string;
		elapsed?: string;
		note?: string;
		error?: { body: string };
		phone?: boolean;
		downloadHref: string;
		onretry?: () => void;
		onclose: () => void;
		children?: Snippet;
	};
	let { name, meta, status, step, elapsed, note, error, phone = false, downloadHref, onretry, onclose, children }: Props = $props();

	let closeBtn = $state<HTMLButtonElement>();
	$effect(() => closeBtn?.focus());

	function onkeydown(event: KeyboardEvent) {
		if (event.key !== 'Escape' || event.defaultPrevented) return;
		event.preventDefault();
		onclose();
	}

	let startY: number | null = null;
	const ontouchstart = (event: TouchEvent) => (startY = event.touches[0]?.clientY ?? null);
	function ontouchend(event: TouchEvent) {
		const endY = event.changedTouches[0]?.clientY;
		if (phone && startY !== null && endY !== undefined && endY - startY > 80) onclose();
		startY = null;
	}
</script>

<svelte:window {onkeydown} />

<div
	role="dialog"
	tabindex="-1"
	aria-label={name}
	class="cfv-panel"
	data-phone={phone ? 'true' : undefined}
	{ontouchstart}
	{ontouchend}
>
	<header class="cfv-head">
		{#if phone}
			<button bind:this={closeBtn} type="button" aria-label={m.action_close()} class="cfv-ic-btn cfv-ic-circle" onclick={onclose}>
				<Icon icon={X} size={16} />
			</button>
		{:else}
			<span class="cfv-file-ic" aria-hidden="true"><Icon icon={FileText} size={14} /></span>
		{/if}
		<span class="cfv-copy">
			<span class="cfv-name">{name}</span>
			<span class="cfv-meta">{meta}</span>
		</span>
		<a href={downloadHref} download aria-label={m.files_download_name({ name })} class="cfv-ic-btn">
			<Icon icon={Download} size={16} />
		</a>
		{#if !phone}
			<button bind:this={closeBtn} type="button" aria-label={m.action_close()} class="cfv-ic-btn" onclick={onclose}>
				<Icon icon={X} size={16} />
			</button>
		{/if}
	</header>

	{#if status === 'error' && error}
		<div class="cfv-error">
			<span class="cfv-err-ic"><Icon icon={CircleAlert} size={phone ? 20 : 18} /></span>
			<p class="cfv-err-title">{m.files_viewer_error_title()}</p>
			<p class="cfv-err-body">{error.body}</p>
			<div class="cfv-err-acts">
				{#if onretry}
					<Button variant={phone ? 'primary' : 'secondary'} onclick={onretry}>
						<Icon icon={RotateCcw} size={14} />
						<span>{m.files_try_again()}</span>
					</Button>
				{/if}
				<Button variant={phone ? 'secondary' : 'ghost'} href={downloadHref}>
					<Icon icon={Download} size={14} />
					<span>{m.files_download()}</span>
				</Button>
			</div>
		</div>
	{:else}
		{#if status === 'loading'}
			<p role="status" class="cfv-status">
				<span class="cfv-spin" aria-hidden="true"><Icon icon={LoaderCircle} size={12} /></span>
				<span>{step}</span>
				{#if elapsed}<span class="cfv-elapsed">· {elapsed}</span>{/if}
			</p>
		{/if}
		<div class="cfv-body">
			{@render children?.()}
			{#if status === 'loading'}
				<div aria-hidden="true" class="cfv-skel">
					<Skeleton shape="line" width="42%" height="10px" />
					<Skeleton shape="line" width="100%" height="10px" />
					<Skeleton shape="line" width="76%" height="8px" />
					<Skeleton shape="line" width="100%" height="8px" />
					<Skeleton shape="line" width="64%" height="8px" />
					<Skeleton shape="line" width="100%" height="8px" />
					<Skeleton shape="line" width="84%" height="8px" />
				</div>
			{/if}
		</div>
		{#if status === 'loading' && note}
			<p class="cfv-note">{note}</p>
		{/if}
	{/if}
</div>

<style>
	.cfv-panel {
		display: flex;
		flex-direction: column;
		height: 100%;
		width: 440px;
		flex-shrink: 0;
		background: var(--nv-bg);
		color: var(--nv-text);
		border-inline-start: 1px solid var(--nv-border);
		outline: none;
	}

	.cfv-panel[data-phone='true'] {
		position: fixed;
		inset: 0;
		z-index: 60;
		height: 100dvh;
		width: 100%;
		border-inline-start: 0;
	}

	.cfv-head {
		display: flex;
		align-items: center;
		gap: 10px;
		min-height: 52px;
		padding: 0 12px 0 16px;
		border-bottom: 1px solid var(--nv-border);
		flex-shrink: 0;
	}

	.cfv-panel[data-phone='true'] .cfv-head {
		min-height: calc(56px + env(safe-area-inset-top, 0px));
		padding: env(safe-area-inset-top, 0px) 12px 0 14px;
	}

	.cfv-file-ic {
		display: inline-flex;
		color: var(--nv-text-2);
		flex-shrink: 0;
	}

	.cfv-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.cfv-name {
		font-family: var(--nv-font-mono);
		font-size: 13px;
		color: var(--nv-text);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.cfv-meta {
		font-family: var(--nv-font-mono);
		font-size: 11px;
		color: var(--nv-text-3);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.cfv-ic-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-2);
		text-decoration: none;
		cursor: pointer;
		flex-shrink: 0;
	}

	.cfv-ic-btn:hover,
	.cfv-ic-btn:active {
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.cfv-ic-circle {
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
	}

	@media (pointer: coarse) {
		.cfv-ic-btn {
			width: 44px;
			height: 44px;
		}
	}

	.cfv-status {
		margin: 0;
		display: flex;
		align-items: center;
		gap: 8px;
		min-height: 40px;
		padding: 0 16px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-surface);
		font-family: var(--nv-font-mono);
		font-size: 11.5px;
		color: var(--nv-text-2);
		flex-shrink: 0;
	}

	.cfv-spin {
		display: inline-flex;
		animation: cfv-rot 1s linear infinite;
	}

	@keyframes cfv-rot {
		to {
			transform: rotate(360deg);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.cfv-spin {
			animation: none;
		}
	}

	.cfv-elapsed {
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.cfv-body {
		position: relative;
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		padding: 16px;
		background: var(--nv-surface-2);
	}

	.cfv-panel[data-phone='true'] .cfv-body {
		padding: 12px;
	}

	.cfv-skel {
		position: absolute;
		inset: 16px;
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 20px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.cfv-panel[data-phone='true'] .cfv-skel {
		inset: 12px;
	}

	.cfv-note {
		margin: 0;
		padding: 8px 16px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-surface);
		font-family: var(--nv-font-mono);
		font-size: 11px;
		color: var(--nv-text-3);
		flex-shrink: 0;
	}

	.cfv-error {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		justify-content: center;
		gap: 10px;
		padding: 28px;
	}

	.cfv-err-ic {
		display: inline-flex;
		color: var(--nv-danger);
	}

	.cfv-err-title {
		margin: 0;
		font-size: 15px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.cfv-err-body {
		margin: 0;
		font-size: 13.5px;
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.cfv-err-acts {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
		padding-top: 6px;
	}
</style>
