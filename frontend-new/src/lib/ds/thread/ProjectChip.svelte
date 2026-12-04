<script lang="ts">
	import { ArrowUpRight, Clapperboard, Code, Presentation } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '../foundations/Icon.svelte';
	import type { ChatProjectType } from './ChatProjectCard.svelte';

	// Chat responses → Projects made in chat → Chat / Project Chip (Mna8Z): the chat's shortcut to the
	// project it started, after the chat's name in the top bar. 24 high on surface-2, the kind's icon
	// and the name in caption, an arrow after; it opens the project.
	type Props = { name: string; type: ChatProjectType; href: string };
	let { name, type, href }: Props = $props();
	const ICON = { web: Code, presentation: Presentation, video: Clapperboard } as const;
</script>

<a
	{href}
	aria-label={m.project_chip_open({ name })}
	class="inline-flex h-6 max-w-60 shrink-0 items-center gap-1.5 rounded-sm bg-surface-2 px-2 text-text-2 outline-offset-2 hover:text-text focus-visible:outline-2 focus-visible:outline-focus"
>
	<Icon icon={ICON[type]} size={12} />
	<span class="truncate text-caption">{name}</span>
	<span class="inline-flex text-text-3"><Icon icon={ArrowUpRight} size={12} /></span>
</a>
