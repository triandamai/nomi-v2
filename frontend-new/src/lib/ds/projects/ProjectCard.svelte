<script lang="ts" module>
	export type ProjectStatus = 'live' | 'building' | 'stopped' | 'failed' | 'draft' | 'importing' | 'attention' | 'down';
</script>

<script lang="ts">
	import { tick } from 'svelte';
	import { Activity, ArrowRight, ArrowUpRight, Clapperboard, Ellipsis, MessageCircle, Play, Presentation, Rocket, Square, Wrench, X } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '../foundations/Icon.svelte';
	import Button from '../actions/Button.svelte';
	import PhonePill from '../actions/PhonePill.svelte';
	import Status from '../status/Status.svelte';
	import ProjectCardMenu, { type ProjectActions } from './ProjectCardMenu.svelte';
	import type { CrewId } from '../agents/crew';

	type Props = {
		name: string;
		description: string;
		tone: CrewId;
		status: ProjectStatus;
		statusLabel?: string;
		meta?: string;
		detail?: string;
		url?: string;
		questions?: number;
		footer: string;
		href?: string;
		onaction?: () => void;
		actions?: ProjectActions;
		selected?: boolean;
		onselect?: () => void;
		renaming?: boolean;
		onrename?: (name: string) => void;
		oncancelrename?: () => void;
		phone?: boolean;
		onmore?: () => void;
		kind?: 'web' | 'presentation' | 'video';
	};
	let {
		name,
		description,
		tone,
		status,
		statusLabel,
		meta,
		detail,
		url,
		questions = 0,
		footer,
		href,
		onaction,
		actions,
		selected = false,
		onselect,
		renaming = false,
		onrename,
		oncancelrename,
		phone = false,
		onmore,
		kind = 'web',
	}: Props = $props();
	const bySora = $derived(kind !== 'web');

	const initial = () => name;
	let draft = $state(initial());
	let field: HTMLInputElement | undefined = $state();
	const startedRenaming = () => renaming;
	let wasRenaming = startedRenaming();

	$effect(() => {
		if (renaming && !wasRenaming) {
			draft = name;
			tick().then(() => field?.select());
		}
		wasRenaming = renaming;
	});

	const label = $derived(
		statusLabel ??
		{
			live: m.projects_status_live(),
			building: m.projects_status_building(),
			stopped: m.projects_status_stopped(),
			failed: m.projects_status_failed(),
			draft: m.projects_status_draft(),
			importing: m.projects_status_importing(),
			attention: questions === 1 ? m.projects_status_question() : m.projects_status_questions({ count: questions }),
			down: m.projects_status_down(),
		}[status],
	);
	const statusKind = $derived(
		({ live: 'live', building: 'working', importing: 'working', stopped: 'idle', draft: 'idle', failed: 'failed', down: 'failed', attention: 'attention' } as const)[status],
	);
	const action = $derived(
		(
			{
				live: { label: m.projects_action_open(), variant: 'secondary', iconEnd: ArrowRight },
				building: { label: m.projects_action_stop(), variant: 'ghost', iconStart: Square },
				stopped: { label: m.projects_action_resume(), variant: 'secondary', iconEnd: Play },
				failed: { label: m.projects_action_fix(), variant: 'inverse', iconEnd: Wrench },
				draft: { label: m.projects_action_deploy(), variant: 'secondary', iconEnd: Rocket },
				importing: { label: m.action_cancel(), variant: 'ghost', iconStart: X },
				attention: { label: m.projects_action_answer(), variant: 'inverse', iconEnd: MessageCircle },
				down: { label: m.projects_action_check(), variant: 'inverse', iconEnd: Activity },
			} as const
		)[status],
	);

	function onkeydown(event: KeyboardEvent) {
		if (renaming || event.target instanceof HTMLInputElement) return;
		const mod = event.metaKey || event.ctrlKey;
		const run = event.key === 'F2' ? actions?.onrename : mod && event.key.toLowerCase() === 'd' ? actions?.onduplicate : mod && event.key.toLowerCase() === 'e' ? actions?.onexport : undefined;
		if (!run) return;
		event.preventDefault();
		run();
	}

	function onclick(event: MouseEvent) {
		if (!onselect || renaming) return;
		if (event.target instanceof Element && event.target.closest('a, button, input, [role="menu"]')) return;
		onselect();
	}

	function onfieldkey(event: KeyboardEvent) {
		if (event.isComposing) return;
		if (event.key === 'Enter') {
			event.preventDefault();
			const next = draft.trim();
			if (next && next !== name) onrename?.(next);
			else oncancelrename?.();
		} else if (event.key === 'Escape') {
			event.preventDefault();
			draft = name;
			oncancelrename?.();
		}
	}
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_click_events_have_key_events -->
<article
	aria-label={name}
	{onkeydown}
	{onclick}
	class={[
		'flex max-w-full shrink-0 flex-col gap-3.5 rounded-lg bg-surface p-5 shadow-card transition-surface',
		phone ? 'w-full' : 'min-h-48 w-96 hover:shadow-card-hover',
		onselect && 'cursor-pointer',
		selected && 'outline-2 -outline-offset-2 outline-accent',
	]}
>
	<div class="flex items-center gap-3">
		{#if bySora}
			<span class={['inline-flex shrink-0 items-center justify-center rounded-sm bg-crew-sora-bg text-crew-sora-ink', phone ? 'size-10' : 'size-9']}>
				<Icon icon={kind === 'video' ? Clapperboard : Presentation} size={phone ? 20 : 18} />
			</span>
		{:else}
			<span class={['inline-flex shrink-0 items-center justify-center rounded-sm', phone ? 'size-10' : 'size-9']} style="background: var(--crew-{tone}-bg)">
				<span aria-hidden="true" class={['font-app font-semibold', phone ? 'text-phone-title' : 'text-body']} style="color: var(--crew-{tone}-ink)">{name.charAt(0).toUpperCase()}</span>
			</span>
		{/if}
		<div class="flex min-w-0 flex-1 flex-col gap-0.5">
			{#if renaming}
				<span class="flex h-7 items-center rounded-xs border border-accent bg-bg px-2">
					<input
						bind:this={field}
						bind:value={draft}
						onkeydown={onfieldkey}
						aria-label={m.projects_rename_label()}
						spellcheck="false"
						class="min-w-0 flex-1 bg-transparent text-ui font-medium text-text caret-accent outline-none"
					/>
				</span>
				<span class="truncate text-micro text-text-3">{m.projects_rename_hint()}</span>
			{:else}
				<h3 class={['m-0 truncate font-medium text-text', phone ? 'text-phone' : 'text-title']}>
					{#if onselect}
						<button type="button" aria-pressed={selected} onclick={onselect} class="block max-w-full cursor-pointer truncate rounded-xs text-start outline-offset-2">{name}</button>
					{:else}
						{name}
					{/if}
				</h3>
				<p class={['m-0 text-text-3', phone ? 'line-clamp-2 text-ui leading-snug' : 'truncate text-caption']}>{description}</p>
			{/if}
		</div>
		{#if phone && onmore}
			<button type="button" aria-label={m.projects_actions({ name })} class="inline-flex size-9 shrink-0 cursor-pointer items-center justify-center rounded-full text-text-3 outline-offset-1" onclick={onmore}>
				<Icon icon={Ellipsis} size={20} />
			</button>
		{:else if actions && !phone}<ProjectCardMenu {name} {actions} live={status === 'live' && !bySora} />{/if}
	</div>
	<div
		data-testid="status-zone"
		class={[
			'flex shrink-0 flex-col justify-center gap-1.5 rounded-md px-3.5 py-2.5',
			status === 'failed' || status === 'down' ? 'bg-danger-bg' : status === 'attention' ? 'bg-warning-bg' : 'bg-surface-subtle',
		]}
	>
		<div class="flex items-center justify-between gap-3">
			<Status kind={statusKind} {label} agent={bySora ? 'sora' : 'koda'} />
			{#if meta}<span class="shrink-0 text-micro text-text-3 tabular-nums">{meta}</span>{/if}
		</div>
		{#if url}
			<a
				href="https://{url}"
				target="_blank"
				rel="noopener noreferrer"
				class="flex min-w-0 items-center gap-1.5 rounded-xs text-micro text-text-3 outline-offset-2 transition-press hover:text-text"
			>
				<span class="min-w-0 flex-1 truncate">{url}</span>
				<Icon icon={ArrowUpRight} size={12} />
			</a>
		{:else if detail}
			<p class={['m-0 truncate text-micro', status === 'failed' || status === 'down' ? 'text-text-2' : 'text-text-3']}>{detail}</p>
		{/if}
	</div>
	<div class="mt-auto flex items-center gap-2 border-t border-border-subtle pt-3">
		<p class="m-0 min-w-0 flex-1 truncate text-micro text-text-3 tabular-nums">{footer}</p>
		{#if phone}
			{#if (status === 'live' || bySora) && href}
				<PhonePill label={m.projects_action_open()} icon={ArrowRight} {href} />
			{:else if onaction}
				<PhonePill variant={action.variant} label={action.label} icon={'iconStart' in action ? action.iconStart : action.iconEnd} onclick={onaction} />
			{/if}
		{:else if (status === 'live' || bySora) && href}
			<Button variant="secondary" size="sm" label={m.projects_action_open()} iconEnd={ArrowRight} {href} />
		{:else if onaction}
			<Button variant={action.variant} size="sm" label={action.label} iconStart={'iconStart' in action ? action.iconStart : undefined} iconEnd={'iconEnd' in action ? action.iconEnd : undefined} onclick={onaction} />
		{/if}
	</div>
</article>
