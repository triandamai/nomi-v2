<script lang="ts" module>
	export type ProjectParts = { code: string; url: string; data: string; deploys: string; members: string };
	export type ProjectChat = { title: string; age: string; href: string };
</script>

<script lang="ts">
	import type { Snippet } from 'svelte';
	import { ArrowRight, ArrowUpRight, Clapperboard, Database, Download, FileText, FileVideo, Film, GitBranch, Globe, History, Plus, Presentation, Rocket, Users, X } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '../foundations/Icon.svelte';
	import Mascot from '../agents/Mascot.svelte';
	import SectionLabel from '../status/SectionLabel.svelte';
	import type { CrewId } from '../agents/crew';

	// Design System / Projects → Project / Detail Panel (I1bGE): the selected project beside the
	// grid. 380 wide on the page colour (border inside), in three parts under lines drawn inside:
	//  · its tile (32), name and live line, a 28 close; a 132 tall picture of the app (radius 6, a
	//    strong stroke over its edge); Open workspace (inverse, the rest of the row) and Visit, both
	//    32 tall (taller than Button, as the pen draws them);
	//  · what's in it: 31 rows (a 14px icon, a 72 key, the value in mono, Export on the code);
	//  · its chats (Koda's mascot, the title, the age; 36 rows under a stroke) and Ask Koda.
	// `docked` is how the Projects page draws it beside the list (App / Projects JyWON): the column's
	// full height and width (380 there, the phone's width on a phone), no radius, one stroke on its
	// left. `ask` takes Ask Koda's place while the person
	// asks (the Ask Field, Detail panel flow step 2).
	type Props = {
		name: string;
		tone: CrewId;
		/** "live · deploy #14 · 2d ago": after the live dot when it's live. */
		live?: string;
		/** A picture of the app. */
		preview: Snippet;
		workspaceHref: string;
		/** The live address, to visit. */
		url?: string;
		parts: ProjectParts;
		onexport?: () => void;
		chats: ProjectChat[];
		onask: () => void;
		/** Shown in place of Ask Koda: the field the person asks in. */
		ask?: Snippet;
		onclose: () => void;
		docked?: boolean;
		/** A presentation or a video (Detail Panel / Presentation eDSBJ, Video w3wvff): Sora's tint and icon, Open in its studio, and only Kind and Members. */
		kind?: 'web' | 'presentation' | 'video';
		/** A presentation's or a video's facts, where known: its slides or scenes, versions and files; a dash otherwise. */
		made?: { size?: string; versions?: string; files?: string };
	};
	let { name, tone, live, preview, workspaceHref, url, parts, onexport, chats, onask, ask, onclose, docked = false, kind = 'web', made = {} }: Props = $props();
	const bySora = $derived(kind !== 'web');
	const KIND_ICON = { web: GitBranch, presentation: Presentation, video: Film } as const;

	const rows = $derived(bySora ? [
		{ icon: KIND_ICON[kind], key: kind === 'video' ? m.projects_part_scenes() : m.projects_part_slides(), value: made.size ?? '—', code: false },
		{ icon: History, key: m.projects_part_versions(), value: made.versions ?? '—', code: false },
		{ icon: kind === 'video' ? FileVideo : FileText, key: m.projects_part_files(), value: made.files ?? '—', code: false },
		{ icon: Users, key: m.projects_part_members(), value: parts.members, code: false },
	] : [
		{ icon: GitBranch, key: m.projects_part_code(), value: parts.code, code: true },
		{ icon: Globe, key: m.projects_part_url(), value: parts.url, code: false },
		{ icon: Database, key: m.projects_part_data(), value: parts.data, code: false },
		{ icon: Rocket, key: m.projects_part_deploys(), value: parts.deploys, code: false },
		{ icon: Users, key: m.projects_part_members(), value: parts.members, code: false },
	]);
</script>

<aside aria-label={name} class={['flex max-w-full flex-col bg-bg', docked ? 'relative min-h-full w-full' : 'w-95 rounded-md outline -outline-offset-1 outline-border']}>
	{#if docked}<span aria-hidden="true" class="absolute inset-y-0 left-0 w-px bg-border"></span>{/if}
	<div class="flex flex-col gap-3.5 border-b border-border px-5 pt-5 pb-3.75">
		<div class="flex items-center gap-3">
			{#if bySora}
				<span class="inline-flex size-8 shrink-0 items-center justify-center rounded-sm bg-crew-sora-bg text-crew-sora-ink"><Icon icon={KIND_ICON[kind]} size={16} /></span>
			{:else}
				<span class="inline-flex size-8 shrink-0 items-center justify-center rounded-sm" style="background: var(--crew-{tone}-bg)">
					<span aria-hidden="true" class="font-app text-body font-semibold" style="color: var(--crew-{tone}-ink)">{name.charAt(0).toUpperCase()}</span>
				</span>
			{/if}
			<div class="flex min-w-0 flex-1 flex-col gap-0.5">
				<h2 class="truncate text-ui font-medium text-text">{name}</h2>
				{#if live}
					<p class="flex min-w-0 items-center gap-1.5">
						<span class="size-1.5 shrink-0 rounded-full bg-accent"></span>
						<span class="truncate font-mono text-label text-text-3">{live}</span>
					</p>
				{/if}
			</div>
			<button
				type="button"
				aria-label={m.action_close()}
				onclick={onclose}
				class="inline-flex size-7 shrink-0 cursor-pointer items-center justify-center rounded-sm text-text-3 outline-offset-1 hover:bg-surface-2 hover:text-text pointer-coarse:size-11"
			>
				<Icon icon={X} size={16} />
			</button>
		</div>
		<div role="img" aria-label={m.projects_detail_preview({ name })} class="h-33 overflow-hidden rounded-sm outline -outline-offset-1 outline-border-strong">{@render preview()}</div>
		<div class="flex gap-2">
			<a
				href={workspaceHref}
				class="inline-flex h-8 min-w-0 flex-1 items-center justify-center gap-1.5 rounded-sm bg-text text-ui font-medium text-bg outline-offset-0 focus-visible:outline-3 pointer-coarse:min-h-11"
			>
				{kind === 'presentation' ? m.projects_open_presentation() : kind === 'video' ? m.projects_open_video() : m.projects_menu_open()}
				<Icon icon={ArrowRight} size={14} />
			</a>
			{#if url}
				<a
					href="https://{url}"
					target="_blank"
					rel="noopener noreferrer"
					class="inline-flex h-8 shrink-0 items-center gap-1.5 rounded-sm border border-border-strong px-2.75 text-ui text-text outline-offset-0 hover:bg-surface-2 focus-visible:border-transparent focus-visible:outline-3 pointer-coarse:min-h-11"
				>
					{m.projects_detail_visit()}
					<span class="inline-flex text-text-2"><Icon icon={ArrowUpRight} size={14} /></span>
				</a>
			{/if}
		</div>
	</div>
	<div class="flex flex-col px-5 pt-4 pb-2">
		<SectionLabel label={m.projects_detail_parts()} />
		<dl class="mt-3 flex flex-col gap-0.5">
			{#each rows as row (row.key)}
				<div class="flex items-center gap-2.5 py-1.75">
					<span class="inline-flex text-text-3"><Icon icon={row.icon} size={14} /></span>
					<dt class="w-18 shrink-0 text-ui text-text-2">{row.key}</dt>
					<dd class="min-w-0 flex-1 truncate font-mono text-label text-text">{row.value}</dd>
					{#if row.code && onexport}
						<button type="button" onclick={onexport} class="inline-flex shrink-0 cursor-pointer items-center gap-1 rounded-xs text-caption text-text-2 outline-offset-2 hover:text-text">
							<Icon icon={Download} size={12} />
							{m.projects_detail_export()}
						</button>
					{/if}
				</div>
			{/each}
		</dl>
	</div>
	<div class="flex flex-col gap-2 border-t border-border px-5 pt-3.75 pb-4">
		<p class="flex items-center justify-between font-mono text-label text-text-3">
			<span class="tracking-label uppercase">{m.projects_detail_chats()}</span>
			<span>{chats.length}</span>
		</p>
		{#each chats as chat (chat.href)}
			<a href={chat.href} class="flex items-center gap-2.5 rounded-sm border border-border px-2.25 py-1.75 outline-offset-1 hover:bg-surface">
				<Mascot agent={bySora ? 'sora' : 'koda'} size={20} live />
				<span class="min-w-0 flex-1 truncate text-ui text-text">{chat.title}</span>
				<span class="shrink-0 font-mono text-label text-text-3">{chat.age}</span>
			</a>
		{/each}
		{#if ask}
			{@render ask()}
		{:else}
			<button type="button" onclick={onask} class="inline-flex cursor-pointer items-center gap-1.5 self-start rounded-xs py-1 text-ui text-text-2 outline-offset-2 hover:text-text">
				<Icon icon={Plus} size={14} />
				{bySora ? m.projects_detail_ask_sora() : m.projects_detail_ask()}
			</button>
		{/if}
	</div>
</aside>
