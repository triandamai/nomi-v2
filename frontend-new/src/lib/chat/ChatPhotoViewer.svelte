<script lang="ts">
	import { Download, Image, X, ZoomIn, ZoomOut } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	type Props = {
		name: string;
		meta: string;
		src: string;
		where: string;
		phone?: boolean;
		downloadHref: string;
		onclose: () => void;
	};
	let { name, meta, src, where, phone = false, downloadHref, onclose }: Props = $props();

	const STEPS = [0.5, 0.75, 1, 1.25, 1.5, 1.75, 2];
	let step = $state(2);
	const zoom = $derived(STEPS[step]);

	function modal(dialog: HTMLDialogElement) {
		dialog.showModal();
	}

	let startY: number | null = null;
	const ontouchstart = (event: TouchEvent) => (startY = event.touches[0]?.clientY ?? null);
	function ontouchend(event: TouchEvent) {
		const endY = event.changedTouches[0]?.clientY;
		if (phone && startY !== null && endY !== undefined && endY - startY > 80) onclose();
		startY = null;
	}
</script>

<dialog
	use:modal
	aria-label={name}
	class="cpv-dialog"
	data-phone={phone ? 'true' : undefined}
	oncancel={(event) => {
		event.preventDefault();
		onclose();
	}}
	{ontouchstart}
	{ontouchend}
>
	<header class="cpv-head">
		{#if phone}
			<!-- svelte-ignore a11y_autofocus -->
			<button type="button" autofocus aria-label={m.action_close()} class="cpv-btn cpv-circle" onclick={onclose}>
				<Icon icon={X} size={16} />
			</button>
		{:else}
			<span class="cpv-ic" aria-hidden="true"><Icon icon={Image} size={14} /></span>
		{/if}
		<span class="cpv-copy">
			<span class="cpv-name">{name}</span>
			<span class="cpv-meta">{meta}</span>
		</span>
		{#if !phone}
			<button type="button" aria-label={m.files_zoom_out()} disabled={step === 0} class="cpv-btn" onclick={() => (step = Math.max(0, step - 1))}>
				<Icon icon={ZoomOut} size={16} />
			</button>
			<span aria-live="polite" class="cpv-zoom">{Math.round(zoom * 100)}%</span>
			<button type="button" aria-label={m.files_zoom_in()} disabled={step === STEPS.length - 1} class="cpv-btn" onclick={() => (step = Math.min(STEPS.length - 1, step + 1))}>
				<Icon icon={ZoomIn} size={16} />
			</button>
		{/if}
		<a href={downloadHref} download aria-label={m.files_download_name({ name })} class="cpv-btn">
			<Icon icon={Download} size={16} />
		</a>
		{#if !phone}
			<!-- svelte-ignore a11y_autofocus -->
			<button type="button" autofocus aria-label={m.action_close()} class="cpv-btn" onclick={onclose}>
				<Icon icon={X} size={16} />
			</button>
		{/if}
	</header>
	<div class="cpv-stage">
		<img {src} alt={name} style="transform: scale({zoom})" class="cpv-img" />
	</div>
	<footer class="cpv-foot">
		<span class="cpv-where">{where}</span>
		<span class="cpv-hint">{phone ? m.files_swipe_closes() : m.files_esc_closes()}</span>
	</footer>
</dialog>

<style>
	.cpv-dialog {
		display: flex;
		flex-direction: column;
		margin: auto;
		width: min(900px, 100%);
		height: min(760px, 100dvh);
		max-width: 100%;
		max-height: 100dvh;
		padding: 0;
		overflow: hidden;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-lg);
		background: var(--nv-bg);
		color: var(--nv-text);
		box-shadow: var(--nv-shadow-float);
	}

	.cpv-dialog::backdrop {
		background: oklch(0 0 0 / 0.56);
		backdrop-filter: blur(4px);
	}

	.cpv-dialog[data-phone='true'] {
		position: fixed;
		inset: 0;
		margin: 0;
		width: 100%;
		height: 100dvh;
		border: 0;
		border-radius: 0;
	}

	.cpv-head {
		display: flex;
		align-items: center;
		gap: 10px;
		min-height: 52px;
		padding: 0 12px 0 16px;
		border-bottom: 1px solid var(--nv-border);
		flex-shrink: 0;
	}

	.cpv-dialog[data-phone='true'] .cpv-head {
		min-height: calc(56px + env(safe-area-inset-top, 0px));
		padding: env(safe-area-inset-top, 0px) 12px 0 14px;
	}

	.cpv-ic {
		display: inline-flex;
		color: var(--nv-text-2);
		flex-shrink: 0;
	}

	.cpv-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.cpv-name {
		font-family: var(--nv-font-mono);
		font-size: 13px;
		color: var(--nv-text);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.cpv-meta {
		font-family: var(--nv-font-mono);
		font-size: 11px;
		color: var(--nv-text-3);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.cpv-zoom {
		font-family: var(--nv-font-mono);
		font-size: 11.5px;
		color: var(--nv-text-2);
		font-variant-numeric: tabular-nums;
	}

	.cpv-btn {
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

	.cpv-btn:hover:not(:disabled),
	.cpv-btn:active:not(:disabled) {
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.cpv-btn:disabled {
		opacity: 0.4;
		cursor: default;
	}

	.cpv-circle {
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
	}

	@media (pointer: coarse) {
		.cpv-btn {
			width: 44px;
			height: 44px;
		}
	}

	.cpv-stage {
		display: flex;
		min-height: 0;
		flex: 1;
		align-items: center;
		justify-content: center;
		overflow: auto;
		padding: 28px;
		background: var(--nv-surface-2);
	}

	.cpv-dialog[data-phone='true'] .cpv-stage {
		padding: 16px;
	}

	.cpv-img {
		max-width: 100%;
		max-height: 100%;
		object-fit: contain;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		transition: transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	@media (prefers-reduced-motion: reduce) {
		.cpv-img {
			transition: none;
		}
	}

	.cpv-foot {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 10px 16px max(10px, env(safe-area-inset-bottom, 0px));
		border-top: 1px solid var(--nv-border);
		font-family: var(--nv-font-mono);
		font-size: 11px;
		flex-shrink: 0;
	}

	.cpv-where {
		flex: 1;
		min-width: 0;
		color: var(--nv-text-2);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.cpv-hint {
		color: var(--nv-text-3);
		flex-shrink: 0;
	}
</style>
