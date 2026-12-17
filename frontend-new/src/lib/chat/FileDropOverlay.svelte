<script lang="ts">
	import { Upload } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	type Props = {
		active: boolean;
		title?: string;
		subtitle?: string;
		scope?: 'panel' | 'viewport';
	};

	let {
		active,
		title = 'Drop to attach for your crew',
		subtitle = 'Images, PDFs, spreadsheets, or docs',
		scope = 'panel',
	}: Props = $props();
</script>

{#if active}
	<div class="fdo-backdrop" data-scope={scope} aria-hidden="true">
		<div class="fdo-card">
			<span class="fdo-icon">
				<Icon icon={Upload} size={22} />
			</span>
			<p class="fdo-title">{title}</p>
			<p class="fdo-sub">{subtitle}</p>
		</div>
	</div>
{/if}

<style>
	.fdo-backdrop {
		position: absolute;
		inset: 10px;
		z-index: 65;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 20px;
		border-radius: var(--nv-r-xl);
		border: 2px dashed var(--nv-accent);
		background: color-mix(in oklab, var(--nv-bg) 82%, transparent);
		backdrop-filter: blur(8px);
		pointer-events: none;
		transition: opacity var(--nv-dur-fast) var(--nv-ease-out);
	}

	.fdo-backdrop[data-scope='viewport'] {
		position: fixed;
		inset: 12px;
	}

	@media (prefers-reduced-motion: no-preference) {
		@starting-style {
			.fdo-backdrop {
				opacity: 0;
			}
		}
	}

	.fdo-card {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 8px;
		text-align: center;
		padding: 22px 28px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-elevated);
		box-shadow: var(--nv-shadow-float);
	}

	.fdo-icon {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 44px;
		height: 44px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.fdo-title {
		margin: 0;
		font-size: 15px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.fdo-sub {
		margin: 0;
		font-size: 13px;
		color: var(--nv-text-3);
	}
</style>
