<script lang="ts">
	import type { Snippet } from 'svelte';
	import { PanelLeft, Plus } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '../foundations/Icon.svelte';
	import Mascot from '../agents/Mascot.svelte';
	import { setRowStyle } from '../navigation/rowStyle';

	type Props = {
		newChatHref: string;
		newChatShortcut?: string;
		oncollapse?: () => void;
		children: Snippet;
		recents?: Snippet;
		footer?: Snippet;
	};
	let { newChatHref, newChatShortcut = '⌘K', oncollapse, children, recents, footer }: Props = $props();

	setRowStyle({ dense: true, icon: 'text-2' });
</script>

<nav aria-label={m.nav_main()} class="flex h-full w-62 max-w-full shrink-0 flex-col gap-5 border-r border-border-subtle bg-surface-subtle px-3 py-4">
	<div class="flex items-center justify-between px-2 py-1">
		<span class="inline-flex items-center gap-2">
			<Mascot agent="nomi" size={20} live />
			<span class="text-title font-semibold tracking-wordmark text-text">nomi</span>
		</span>
		{#if oncollapse}
			<button type="button" aria-label={m.nav_collapse()} class="inline-flex size-8 cursor-pointer items-center justify-center rounded-sm text-text-3 outline-offset-2 transition-press hover:bg-surface-hover hover:text-text active:scale-95 pointer-coarse:size-11" onclick={oncollapse}>
				<Icon icon={PanelLeft} />
			</button>
		{/if}
	</div>
	<a href={newChatHref} class="flex h-9 w-full items-center gap-2 rounded-sm bg-surface px-3 text-ui font-medium text-text shadow-card outline-offset-2 transition-press select-none hover:bg-surface-hover hover:shadow-card-hover active:scale-98 pointer-coarse:min-h-11">
		<Icon icon={Plus} size={15} />
		<span class="flex-1">{m.nav_new_chat()}</span>
		<span class="text-micro font-normal text-text-3 tabular-nums">{newChatShortcut}</span>
	</a>
	<div class="flex flex-col">{@render children()}</div>
	{#if recents}<div class="flex min-h-0 flex-1 flex-col overflow-y-auto">{@render recents()}</div>{:else}<div class="flex-1"></div>{/if}
	{#if footer}<div class="flex flex-col gap-4">{@render footer()}</div>{/if}
</nav>
