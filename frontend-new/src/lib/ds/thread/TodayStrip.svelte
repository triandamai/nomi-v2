<script lang="ts" module>
	export type TodayColumnProps = {
		key: 'out' | 'reminders' | 'plans';
		title: string;
		count: number;
		body: string;
		action: { label: string; href?: string; onclick?: () => void };
	};
</script>

<script lang="ts">
	import { ArrowRight, Bell, Inbox, ListChecks } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '../foundations/Icon.svelte';

	type Props = { columns: TodayColumnProps[]; updated?: string };
	let { columns, updated }: Props = $props();

	const id = $props.id();
	const ICONS = { out: Inbox, reminders: Bell, plans: ListChecks };
</script>

<section aria-labelledby="{id}-title" class="flex w-full flex-col gap-3">
	<header class="flex items-center justify-between text-caption text-text-3">
		<h2 id="{id}-title" class="m-0 font-medium text-text-2">{m.today_title()}</h2>
		{#if updated}<span class="tabular-nums">{m.today_updated({ time: updated })}</span>{/if}
	</header>
	<div class="grid w-full gap-4 md:grid-cols-3">
		{#each columns as column (column.key)}
			<article class="flex min-w-0 flex-col gap-3 rounded-lg bg-surface p-5 shadow-card transition-surface hover:shadow-card-hover">
				<h3 class="m-0 flex items-center gap-2.5">
					<span class={['inline-flex size-7 shrink-0 items-center justify-center rounded-sm text-text-2', column.key === 'out' ? 'bg-crew-nomi-bg text-crew-nomi-ink' : 'bg-crew-rena-bg text-crew-rena-ink']}>
						<Icon icon={ICONS[column.key]} size={14} />
					</span>
					<span class="min-w-0 flex-1 truncate text-ui font-medium text-text">{column.title}</span>
					<span class="text-micro font-medium text-text-3 tabular-nums">{column.count}</span>
				</h3>
				<p class="m-0 text-ui leading-normal text-pretty text-text-2">{column.body}</p>
				{#if column.action.href}
					<a href={column.action.href} class="mt-auto inline-flex items-center gap-1.5 self-start rounded-xs text-ui font-medium text-text outline-offset-2 transition-press hover:text-accent pointer-coarse:min-h-11">
						{column.action.label}<span class="inline-flex text-text-3"><Icon icon={ArrowRight} size={14} /></span>
					</a>
				{:else}
					<button type="button" onclick={column.action.onclick} class="mt-auto inline-flex cursor-pointer items-center gap-1.5 self-start rounded-xs text-ui font-medium text-text outline-offset-2 transition-press hover:text-accent pointer-coarse:min-h-11">
						{column.action.label}<span class="inline-flex text-text-3"><Icon icon={ArrowRight} size={14} /></span>
					</button>
				{/if}
			</article>
		{/each}
	</div>
</section>
