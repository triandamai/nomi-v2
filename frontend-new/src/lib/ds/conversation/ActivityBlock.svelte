<script lang="ts">
	import { Check, CircleAlert, LoaderCircle } from '@lucide/svelte';
	import Icon from '../foundations/Icon.svelte';
	import FileRow from './FileRow.svelte';

	type Props = {
		title: string;
		total?: string;
		state?: 'done' | 'working' | 'failed';
		files: { path: string; change?: string }[];
	};
	let { title, total, state = 'done', files }: Props = $props();
</script>

<section class="flex w-full flex-col overflow-hidden rounded-md bg-surface shadow-card">
	<header class="flex items-center gap-2 border-b border-border-subtle bg-surface-subtle px-3.5 py-2.5">
		<span class={['inline-flex shrink-0', state === 'done' && 'text-accent', state === 'failed' && 'text-danger', state === 'working' && 'animate-spin text-text-2 motion-reduce:animate-none']}>
			<Icon icon={state === 'done' ? Check : state === 'failed' ? CircleAlert : LoaderCircle} size={14} />
		</span>
		<span class="min-w-0 flex-1 truncate text-ui font-medium text-text">{title}</span>
		{#if total}<span class="text-micro font-medium text-text-3 tabular-nums">{total}</span>{/if}
	</header>
	<ul class="m-0 flex list-none flex-col p-0">
		{#each files as file (file.path)}<li><FileRow path={file.path} change={file.change} /></li>{/each}
	</ul>
</section>
