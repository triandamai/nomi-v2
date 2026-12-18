<script lang="ts">
	import { Download } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	type Props = { href: string; label: string; phone?: boolean };
	let { href, label, phone = false }: Props = $props();
</script>

<a {href} download class="pl-btn" data-phone={phone ? '' : undefined}>
	<span class="pl-icon"><Icon icon={Download} size={14} /></span>
	<span>{label}</span>
</a>

<style>
	.pl-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 7px;
		min-height: 36px;
		padding: 0 13px;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-md);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: 13px;
		font-weight: 500;
		line-height: 1;
		text-decoration: none;
		white-space: nowrap;
		transition:
			background-color var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) ease;
	}

	.pl-btn:hover {
		background: var(--nv-surface-hover);
	}

	.pl-btn:active {
		transform: scale(0.98);
	}

	.pl-btn[data-phone] {
		width: 100%;
		min-height: 44px;
		font-size: 14px;
	}

	.pl-icon {
		display: inline-flex;
		color: var(--nv-text-2);
	}

	@media (max-width: 640px) {
		.pl-btn {
			width: 100%;
			min-height: 44px;
			font-size: 14px;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.pl-btn {
			transition: none;
		}

		.pl-btn:active {
			transform: none;
		}
	}
</style>
