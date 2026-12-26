<script lang="ts">
	import { Check } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { m } from '$lib/paraglide/messages';

	type Props = {
		options: { title: string; detail?: string; recommended?: boolean }[];
		picked: string[];
		multiple?: boolean;
		labelledby: string;
		onpick: (title: string) => void;
	};

	let { options, picked, multiple = false, labelledby, onpick }: Props = $props();

	const columns = $derived(options.length % 3 === 0 ? 3 : options.length % 2 === 0 ? 2 : 1);
</script>

<div class="cr-box">
	<div class="cr" role="group" aria-labelledby={labelledby} data-columns={columns}>
		{#each options as option (option.title)}
			<button type="button" class="cr-option" data-option aria-pressed={picked.includes(option.title)} onclick={() => onpick(option.title)}>
				{#if multiple}<span class="cr-mark" aria-hidden="true"><Icon icon={Check} size={12} /></span>{/if}
				<span class="cr-copy">
					<span>{option.title}</span>
					{#if option.detail}<span class="cr-note">{option.detail}</span>{/if}
				</span>
				{#if option.recommended}<span class="cr-note">{m.choice_recommended()}</span>{/if}
			</button>
		{/each}
	</div>
</div>

<style>
	.cr-box {
		width: 100%;
		min-width: 0;
		container-type: inline-size;
	}

	.cr {
		display: flex;
		flex-direction: column;
		overflow: hidden;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-md);
	}

	.cr-option {
		display: flex;
		width: 100%;
		min-width: 0;
		min-height: 44px;
		align-items: center;
		gap: 12px;
		padding: 8px 12px;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font: inherit;
		font-size: var(--nv-text-body);
		line-height: 1.4;
		text-align: start;
		cursor: pointer;
		touch-action: manipulation;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	.cr-option + .cr-option {
		border-top: 1px solid var(--nv-border);
	}

	.cr-option:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: -2px;
	}

	@media (hover: hover) {
		.cr-option:hover {
			background: var(--nv-surface-2);
		}
	}

	.cr-option:active {
		background: var(--nv-surface-2);
	}

	.cr-option[aria-pressed='true'] {
		background: var(--nv-accent-soft);
	}

	.cr-mark {
		display: inline-flex;
		width: 16px;
		height: 16px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border: 1px solid var(--nv-text-3);
		border-radius: 4px;
		color: transparent;
	}

	.cr-option[aria-pressed='true'] .cr-mark {
		border-color: var(--nv-accent);
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	.cr-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		overflow-wrap: anywhere;
	}

	.cr-note {
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		line-height: 1.4;
	}

	.cr-option > .cr-note {
		flex-shrink: 0;
	}

	@container (min-width: 520px) {
		.cr:not([data-columns='1']) {
			display: grid;
			overflow: visible;
			border: 0;
			border-radius: 0;
			gap: 8px;
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.cr[data-columns='3'] {
			grid-template-columns: repeat(3, minmax(0, 1fr));
		}

		.cr:not([data-columns='1']) .cr-option {
			height: 100%;
			border: 1px solid var(--nv-border);
			border-radius: var(--nv-r-md);
		}

		.cr:not([data-columns='1']) .cr-option[aria-pressed='true'] {
			border-color: var(--nv-accent);
		}
	}
</style>
