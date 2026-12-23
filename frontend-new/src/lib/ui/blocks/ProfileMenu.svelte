<script lang="ts">
	import type { ComponentProps } from 'svelte';
	import { BookOpen, Building2, Gauge, HelpCircle, LogOut, Settings, SunMoon, Users } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import type { Theme } from '$lib/theme';
	import Popover from '$lib/ui/primitives/Popover.svelte';
	import ThemeSwitch from './ThemeSwitch.svelte';

	type Row = { label: string; icon: ComponentProps<typeof Icon>['icon']; meta?: string; href?: string; away?: boolean; run?: () => void };
	type Props = {
		name: string;
		initials: string;
		email?: string;
		community?: string | null;
		plan?: { name: string; used: number } | null;
		theme: Theme;
		active?: boolean;
		onTheme: (theme: Theme) => void;
		onSignOut?: () => void;
	};

	let { name, initials, email, community, plan, theme, active = false, onTheme, onSignOut }: Props = $props();

	let open = $state(false);
	let button = $state<HTMLButtonElement>();
	let menu = $state<HTMLDivElement>();

	const rows = $derived<Row[]>([
		{ label: m.nav_settings(), icon: Settings, href: '/settings' },
		{ label: m.settings_workspace_settings(), icon: Building2, href: '/settings/workspaces' },
		...(plan ? [{ label: plan.name, meta: m.plan_used({ percent: String(plan.used) }), icon: Gauge, href: '/settings/plan' }] : []),
	]);
	const support = $derived<Row[]>([
		{ label: m.account_docs(), icon: BookOpen, href: '/docs', away: true },
		{ label: m.account_help(), icon: HelpCircle, href: '/settings/help' },
		...(community ? [{ label: m.account_community(), icon: Users, href: community, away: true }] : []),
	]);

	$effect(() => {
		if (open) menu?.querySelector<HTMLElement>('a, button')?.focus({ preventScroll: true });
	});

	function pick(run?: () => void) {
		open = false;
		button?.focus({ preventScroll: true });
		run?.();
	}

	function onkeydown(event: KeyboardEvent) {
		if (event.key === 'Escape') {
			event.preventDefault();
			event.stopPropagation();
			pick();
			return;
		}
		if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return;
		event.preventDefault();
		const stops = [...(menu?.querySelectorAll<HTMLElement>('a, button') ?? [])];
		const step = event.key === 'ArrowDown' ? 1 : -1;
		stops[(stops.indexOf(document.activeElement as HTMLElement) + step + stops.length) % stops.length]?.focus();
	}
</script>

{#snippet row(item: Row)}
	{#snippet inside()}
		<Icon icon={item.icon} size={16} />
		<span class="pm-label">{item.label}</span>
		{#if item.meta}<span class="pm-meta">{item.meta}</span>{/if}
	{/snippet}
	{#if item.href}
		<a class="pm-row" href={item.href} target={item.away ? '_blank' : undefined} rel={item.away ? 'noreferrer' : undefined} onclick={() => (open = false)}>{@render inside()}</a>
	{:else}
		<button type="button" class="pm-row" onclick={() => pick(item.run)}>{@render inside()}</button>
	{/if}
{/snippet}

<Popover bind:open side="top" ariaLabel={m.nav_account()}>
	{#snippet trigger()}
		<button bind:this={button} type="button" class="pm-avatar" data-active={active || open} aria-label={name} title={name} aria-haspopup="dialog" aria-expanded={open} onclick={() => (open = !open)}>
			{initials}
		</button>
	{/snippet}
	{#snippet content()}
		<div bind:this={menu} class="pm" role="presentation" {onkeydown}>
			<p>{email ?? name}</p>
			<div class="pm-group">{#each rows as item (item.label)}{@render row(item)}{/each}</div>
			<div class="pm-group">{#each support as item (item.label)}{@render row(item)}{/each}</div>
			<div class="pm-group">
				<div class="pm-row pm-theme"><Icon icon={SunMoon} size={16} /><span class="pm-label" aria-hidden="true">{m.account_theme()}</span><ThemeSwitch {theme} {onTheme} /></div>
			</div>
			{#if onSignOut}
				<div class="pm-group">{@render row({ label: m.settings_logout(), icon: LogOut, run: onSignOut })}</div>
			{/if}
		</div>
	{/snippet}
</Popover>

<style>
	.pm-avatar {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		padding: 0;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-family: var(--nv-font-sans);
		font-size: var(--nv-text-sm);
		font-weight: var(--nv-weight-medium);
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.pm-avatar[data-active='true'] {
		background: var(--nv-surface-hover);
	}

	.pm-avatar:active {
		transform: scale(0.96);
	}

	.pm {
		display: flex;
		width: 240px;
		max-height: calc(100dvh - 88px);
		flex-direction: column;
		overflow-y: auto;
		overscroll-behavior: contain;
		font-family: var(--nv-font-sans);
	}

	p,
	.pm-label {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	p {
		margin: 0;
		padding: 6px 10px;
		font-size: 13px;
		line-height: 20px;
		color: var(--nv-text-3);
	}

	.pm-group {
		display: flex;
		flex-direction: column;
	}

	.pm-group + .pm-group {
		margin-top: 6px;
		padding-top: 6px;
		border-top: 1px solid var(--nv-border);
	}

	.pm-row {
		display: flex;
		width: 100%;
		min-height: 36px;
		flex-shrink: 0;
		align-items: center;
		gap: 10px;
		padding: 0 10px;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-2);
		font-family: inherit;
		font-size: 14px;
		line-height: 20px;
		text-align: start;
		text-decoration: none;
		cursor: pointer;
	}

	.pm-label {
		min-width: 0;
		flex: 1;
		color: var(--nv-text);
	}

	.pm-meta {
		flex-shrink: 0;
		font-size: 13px;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.pm-theme {
		min-height: 40px;
		padding-inline-end: 4px;
		cursor: default;
	}

	@media (hover: hover) and (pointer: fine) {
		.pm-avatar:hover,
		.pm-row:not(.pm-theme):hover {
			background: var(--nv-surface-hover);
		}
	}

	@media (pointer: coarse) {
		.pm-row {
			min-height: 44px;
		}
	}
</style>
