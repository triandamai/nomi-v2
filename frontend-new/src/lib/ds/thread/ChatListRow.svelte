<script lang="ts">
	import { Clapperboard, Ellipsis, Globe, MessageSquare, Presentation } from '@lucide/svelte';
	import Icon from '../foundations/Icon.svelte';
	import IconButton from '../actions/IconButton.svelte';
	import Mascot from '../agents/Mascot.svelte';
	import Menu from '../overlays/Menu.svelte';
	import RenameField from '../chat/RenameField.svelte';
	import type { MenuEntry } from '../overlays/MenuPanel.svelte';
	import type { CrewId } from '../agents/crew';

	// Design System / Chat responses → Chats page → Chats / Row (OPbgQ), Row / Working (jurjq) and
	// Row / Hover (mKirE); the tag is Chats / Project Tag (td7lr). [10,8], 12 apart, a bottom stroke: a
	// 32 tile in the crew member's tint (radius 8, their 20 mascot), the title (13, 500) with the
	// project it sits in 8 after it, the line 3 under it (who said it, in text-3, or who is working
	// with the live dot, in text-2), and the time in mono, 56 wide on the right. Hovered or focused,
	// the row takes the surface (radius 6, no stroke) and More takes the time's place. With no crew
	// member known the tile is the chat glyph on surface-2. Renaming puts RenameField in the title's
	// place; F2 on the row starts it.
	type Props = {
		href: string;
		title: string;
		line?: string;
		time: string;
		agent?: CrewId;
		/** "Sora is working · 00:42", in place of the line. */
		working?: string;
		project?: { name: string; kind: 'web' | 'presentation' | 'video'; href: string };
		/** More's label, and its menu. */
		more?: string;
		menu?: MenuEntry[];
		renaming?: boolean;
		onstartrename?: () => void;
		onrename?: (name: string) => void;
		oncancelrename?: () => void;
		/** The hover state without a pointer, for the design sheets. */
		hover?: boolean;
	};
	let { href, title, line, time, agent, working, project, more, menu, renaming = false, onstartrename, onrename, oncancelrename, hover = false }: Props = $props();

	function onkeydown(event: KeyboardEvent) {
		if (event.key !== 'F2' || !onstartrename || renaming) return;
		event.preventDefault();
		onstartrename();
	}
</script>

<div
	data-part="chat-row"
	data-hover={hover || undefined}
	class="group relative flex w-full items-center gap-3 border-b border-border px-2 pt-2.5 pb-2.25 hover:rounded-sm hover:border-transparent hover:bg-surface has-focus-visible:rounded-sm has-focus-visible:border-transparent has-focus-visible:bg-surface data-hover:rounded-sm data-hover:border-transparent data-hover:bg-surface"
>
	{#if agent}
		<span data-part="tile" class="inline-flex size-8 shrink-0 items-center justify-center rounded-inner" style="background: var(--crew-{agent}-bg)"><Mascot {agent} size={20} live={Boolean(working)} /></span>
	{:else}
		<span data-part="tile" class="inline-flex size-8 shrink-0 items-center justify-center rounded-inner bg-surface-2 text-text-2"><Icon icon={MessageSquare} size={14} /></span>
	{/if}
	<span class="flex min-w-0 flex-1 flex-col gap-0.75">
		<span class="flex min-w-0 items-center gap-2">
			{#if renaming && onrename && oncancelrename}
				<span class="relative z-10 flex min-w-0"><RenameField value={title} onsave={onrename} oncancel={oncancelrename} /></span>
			{:else}
				<a {href} {onkeydown} class="truncate rounded-xs text-ui font-medium text-text outline-offset-2 after:absolute after:inset-0">{title}</a>
			{/if}
			{#if project}
				<a href={project.href} class="relative z-10 inline-flex shrink-0 items-center gap-1 bg-surface-2 px-1.5 py-0.5 text-caption text-text-2 outline-offset-2 hover:text-text">
					<span class="inline-flex text-text-3" aria-hidden="true"><Icon icon={project.kind === 'presentation' ? Presentation : project.kind === 'video' ? Clapperboard : Globe} size={12} /></span>
					{project.name}
				</a>
			{/if}
		</span>
		{#if working}
			<span class="flex min-w-0 items-center gap-1.5">
				<span data-part="live-dot" class="size-1.5 shrink-0 rounded-full bg-accent" aria-hidden="true"></span>
				<span class="truncate text-caption text-text-2">{working}</span>
			</span>
		{:else if line}
			<span class="truncate text-caption text-text-3">{line}</span>
		{/if}
	</span>
	<span class="relative flex w-14 shrink-0 items-center justify-end">
		<span class="font-mono text-label text-text-3 group-hover:invisible group-focus-within:invisible group-data-hover:invisible">{time}</span>
		{#if menu && more}
			<span data-part="more" class="absolute right-0 z-10 flex opacity-0 group-hover:opacity-100 group-focus-within:opacity-100 group-data-hover:opacity-100 has-aria-expanded:opacity-100">
				<Menu items={menu} align="end">
					{#snippet trigger(props)}<IconButton {...props} icon={Ellipsis} label={more} variant="ghost" />{/snippet}
				</Menu>
			</span>
		{/if}
	</span>
</div>
