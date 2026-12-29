<script lang="ts">
	import { PanelLeftOpen } from '@lucide/svelte';
	import { invalidateAll } from '$app/navigation';
	import { page } from '$app/state';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import ShellMain from '$lib/ui/shells/ShellMain.svelte';
	import { getMobileDrawer } from './mobileDrawer';

	type Props = { title: string; body: string; back: { label: string; href: string }; retry?: boolean };

	let { title, body, back, retry = false }: Props = $props();

	const drawer = getMobileDrawer();
	let retrying = $state(false);

	async function handleRetry() {
		if (retrying) return;
		retrying = true;
		try {
			await invalidateAll();
			if (page.error) location.reload();
		} finally {
			retrying = false;
		}
	}
</script>

<ShellMain arriving>
	<div class="se-root" data-shell-error>
		{#if drawer}
			<button type="button" class="se-menu" aria-label={m.inbox_open_navigation()} onclick={drawer.open}>
				<Icon icon={PanelLeftOpen} size={18} />
			</button>
		{/if}
		<span class="se-crew" aria-hidden="true">
			<Mascot agent="koda" size={32} live mood="thinking" />
			<Mascot agent="nomi" size={32} live mood="thinking" />
			<Mascot agent="dana" size={32} live mood="thinking" />
		</span>
		<div class="se-copy">
			<h1>{title}</h1>
			<p>{body}</p>
		</div>
		<div class="se-acts">
			{#if retry}<Button size="sm" variant="primary" loading={retrying} onclick={() => void handleRetry()}>{m.error_retry()}</Button>{/if}
			<Button size="sm" variant={retry ? 'secondary' : 'primary'} href={back.href}>{back.label}</Button>
		</div>
	</div>
</ShellMain>

<style>
	.se-root {
		position: relative;
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 20px;
		padding: 32px 16px;
		overflow-y: auto;
		text-align: center;
	}

	.se-menu {
		display: none;
		position: absolute;
		top: calc(12px + env(safe-area-inset-top, 0px));
		left: 16px;
		width: 44px;
		height: 44px;
		align-items: center;
		justify-content: center;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface);
		color: var(--nv-text);
		cursor: pointer;
	}

	.se-crew {
		display: inline-flex;
		align-items: flex-end;
		gap: 12px;
	}

	.se-copy {
		display: flex;
		max-width: 400px;
		flex-direction: column;
		gap: 8px;
	}

	.se-copy h1 {
		margin: 0;
		font-size: var(--nv-text-lg);
		line-height: 24px;
		font-weight: var(--nv-weight-medium);
		color: var(--nv-text);
		text-wrap: balance;
	}

	.se-copy p {
		margin: 0;
		font-size: var(--nv-text-md, 14px);
		line-height: 20px;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.se-acts {
		display: flex;
		flex-wrap: wrap;
		justify-content: center;
		gap: 8px;
	}

	@media (max-width: 768px) {
		.se-menu {
			display: inline-flex;
		}
	}
</style>
