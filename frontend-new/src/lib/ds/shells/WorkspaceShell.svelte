<script lang="ts">
	import type { Snippet } from 'svelte';
	import { m } from '$lib/paraglide/messages';
	import Segmented from '../inputs/Segmented.svelte';

	type Props = { projectbar: Snippet; chat: Snippet; children: Snippet; view?: 'chat' | 'pane' };
	let { projectbar, chat, children, view = $bindable('chat') }: Props = $props();
</script>

<div data-workspace-shell class="flex h-dvh w-full flex-col overflow-hidden bg-bg text-text" style="height: var(--viewport-height, 100dvh);">
	<header class="flex h-13 shrink-0 items-center gap-3 border-b border-border-subtle bg-bg px-4">{@render projectbar()}</header>
	<div class="flex justify-center border-b border-border-subtle p-2 lg:hidden">
		<Segmented
			label={m.workspace_view()}
			options={[
				{ value: 'chat', label: m.workspace_chat() },
				{ value: 'pane', label: m.workspace_preview() },
			]}
			bind:value={view}
		/>
	</div>
	<div class="flex min-h-0 flex-1">
		<section aria-label={m.workspace_chat()} class={['min-h-0 flex-col border-border-subtle bg-bg lg:flex lg:w-110 lg:shrink-0 lg:border-r', view === 'chat' ? 'flex w-full' : 'hidden']}>
			{@render chat()}
		</section>
		<div class={['min-h-0 min-w-0 flex-1 flex-col bg-surface-subtle lg:flex', view === 'pane' ? 'flex' : 'hidden']}>{@render children()}</div>
	</div>
</div>
