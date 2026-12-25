<script lang="ts">
	import '$lib/ui/tokens.css';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import { m } from '$lib/paraglide/messages';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import type { Theme } from '$lib/theme';

	type Props = { text: string; theme: Theme };

	let { text, theme }: Props = $props();

	const shade = $derived(theme === 'light' || theme === 'dark' ? theme : matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark');
</script>

<div class="po-root" data-nv-root data-theme={shade} data-project-opening>
	<header class="po-bar" aria-hidden="true">
		<span class="po-bar-chat"><Skeleton shape="line" width="132px" height="14px" /></span>
		<span class="po-bar-app"><Skeleton shape="line" width="220px" height="14px" /></span>
	</header>
	<div class="po-split">
		<section class="po-chat" aria-label={m.workspace_chat()}>
			<div class="po-thread">
				<p class="po-said">{text}</p>
				<p class="po-line" role="status"><Mascot agent="koda" size={20} live mood="thinking" /><span>{m.preview_place()}</span></p>
			</div>
			<div class="po-box" aria-hidden="true"><Skeleton shape="card" width="100%" height="96px" /></div>
		</section>
		<div class="po-app" aria-hidden="true">
			<div class="po-page">
				<Skeleton shape="line" width="36%" height="20px" />
				<Skeleton shape="card" width="100%" height="180px" />
				<div class="po-cards">
					<Skeleton shape="card" width="100%" height="120px" />
					<Skeleton shape="card" width="100%" height="120px" />
					<Skeleton shape="card" width="100%" height="120px" />
				</div>
			</div>
		</div>
	</div>
</div>

<style>
	.po-root {
		position: fixed;
		inset: 0;
		z-index: 60;
		display: flex;
		flex-direction: column;
		background: var(--nv-bg);
		color: var(--nv-text);
	}

	.po-bar {
		display: flex;
		height: var(--nv-topbar-h);
		min-height: 52px;
		flex-shrink: 0;
		border-block-end: 1px solid var(--nv-border);
	}

	.po-bar-chat,
	.po-bar-app {
		display: flex;
		align-items: center;
		padding-inline: 16px;
	}

	.po-split {
		display: flex;
		min-height: 0;
		flex: 1;
	}

	.po-bar-chat,
	.po-chat {
		box-sizing: border-box;
		width: 351px;
		flex-shrink: 0;
		border-inline-end: 1px solid var(--nv-border);
	}

	.po-chat {
		display: flex;
		min-height: 0;
		flex-direction: column;
	}

	.po-thread {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		gap: 24px;
		overflow-y: auto;
		padding: 20px 16px;
	}

	.po-said {
		align-self: flex-end;
		max-width: min(100%, 560px);
		margin: 0;
		padding: 11px 14px;
		border: 1px solid var(--nv-border);
		border-radius: 16px 16px 4px 16px;
		background: var(--nv-surface-2);
		font-size: 14px;
		line-height: 1.5;
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}

	.po-line {
		display: flex;
		align-items: center;
		gap: 8px;
		margin: 0;
		color: var(--nv-text-2);
		font-size: 14px;
	}

	.po-box {
		flex-shrink: 0;
		padding: 0 12px calc(12px + env(safe-area-inset-bottom, 0px));
	}

	.po-app {
		display: flex;
		min-width: 0;
		flex: 1;
		justify-content: center;
		overflow: hidden;
		padding: 40px 32px;
		background: var(--nv-rail);
	}

	.po-page {
		display: flex;
		width: 100%;
		max-width: 840px;
		flex-direction: column;
		gap: 20px;
	}

	.po-cards {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 16px;
	}

	@media (max-width: 1023px) {
		.po-bar-chat,
		.po-chat {
			width: 321px;
		}
	}

	@media (max-width: 767px) {
		.po-bar-chat,
		.po-chat {
			width: 100%;
			border-inline-end: 0;
		}

		.po-bar-app,
		.po-app {
			display: none;
		}

		.po-said {
			max-width: min(84%, 300px);
			font-size: 15px;
			line-height: 1.45;
		}
	}

	@media (prefers-reduced-motion: no-preference) {
		.po-root {
			animation: po-in var(--nv-dur-base) var(--nv-ease-out);
		}
	}

	@keyframes po-in {
		from {
			opacity: 0;
		}
	}
</style>
