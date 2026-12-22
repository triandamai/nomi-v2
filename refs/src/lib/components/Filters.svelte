<script lang="ts">
	import { Check, ChevronRight } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { GROUP_KEYS, GROUPS, type GroupKey } from '$refs/categories';
	import { toggleCategory, withParam, type SearchInput } from '$refs/search-query';
	import type { CategoryCounts } from '$server/search';

	type Props = { params: URLSearchParams; input: SearchInput; counts: CategoryCounts };
	let { params, input, counts }: Props = $props();

	const OPEN_AT_FIRST: GroupKey[] = ['kind', 'styles'];

	const isChosen = (group: GroupKey, key: string) => input[group]?.includes(key) ?? false;
</script>

{#each GROUP_KEYS as group (group)}
	<details class="group" open={OPEN_AT_FIRST.includes(group) || Boolean(input[group])}>
		<summary>
			<span class="chevron"><Icon icon={ChevronRight} size={14} /></span>
			{GROUPS[group].label}
			{#if input[group]}<span class="chosen">{input[group].length} chosen</span>{/if}
		</summary>
		<ul>
			{#each GROUPS[group].options as { key, label, about } (key)}
				<li>
					{#if isChosen(group, key)}
						<a class="option" href={toggleCategory(params, group, key)} title={about || undefined} aria-current="true" data-sveltekit-keepfocus data-sveltekit-noscroll>
							<span class="name">{label}</span><Icon icon={Check} size={14} label="Chosen" />
						</a>
					{:else if counts[group][key]}
						<a class="option" href={toggleCategory(params, group, key)} title={about || undefined} data-sveltekit-keepfocus data-sveltekit-noscroll>
							<span class="name">{label}</span><span class="count">{counts[group][key]}</span>
						</a>
					{:else}
						<span class="option none"><span class="name">{label}</span><span class="count">0</span></span>
					{/if}
				</li>
			{/each}
		</ul>
	</details>
{/each}
<a class="option cards" href={withParam(params, 'cards', input.textCards ? null : '1')} aria-current={input.textCards ? 'true' : undefined}>
	<span class="name">Notes without a picture</span>
	{#if input.textCards}<Icon icon={Check} size={14} label="Chosen" />{/if}
</a>

<style>
	.group {
		border-bottom: 1px solid var(--nv-border);
	}

	summary {
		display: flex;
		min-height: 40px;
		align-items: center;
		gap: 6px;
		border-radius: var(--nv-r-sm);
		color: var(--nv-text);
		font-size: var(--nv-text-control);
		font-weight: var(--nv-weight-medium);
		list-style: none;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
	}

	summary::-webkit-details-marker {
		display: none;
	}

	.chevron {
		display: inline-flex;
		color: var(--nv-text-3);
		transition: transform var(--nv-dur-base) var(--nv-ease-out);
	}

	details[open] .chevron {
		transform: rotate(90deg);
	}

	.chosen {
		margin-inline-start: auto;
		padding-inline-end: 8px;
		color: var(--nv-accent-text);
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-regular);
	}

	ul {
		margin: 0;
		padding: 0 0 8px;
		list-style: none;
	}

	.option {
		display: flex;
		min-height: 32px;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 0 8px 0 20px;
		border-radius: var(--nv-r-sm);
		color: var(--nv-text-2);
		font-size: var(--nv-text-control);
		text-decoration: none;
		touch-action: manipulation;
	}

	.cards {
		margin-block: 8px;
	}

	.option[aria-current] {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.name {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.none {
		opacity: 0.5;
	}

	.count {
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
	}

	:is(summary, .option):focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: -2px;
	}

	@media (hover: hover) and (pointer: fine) {
		.option:not([aria-current], .none):hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	@media (max-width: 768px) {
		summary,
		.option {
			min-height: 44px;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.chevron {
			transition: none;
		}
	}
</style>
