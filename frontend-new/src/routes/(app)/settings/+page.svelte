<script lang="ts">
	import { getAccountContext } from '$lib/accountContext';
	import { browser } from '$app/environment';
	import { goto } from '$app/navigation';
	import {
		Bell,
		BookOpen,
		Brain,
		Building2,
		ChevronRight,
		Cpu,
		HelpCircle,
		Lightbulb,
		PanelLeftOpen,
		LogOut,
		Moon,
		Plug,
		Scale,
		Settings2,
		Sparkles,
		Sun,
		User,
		Users,
	} from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import { phoneView } from '$lib/phone.svelte';
	import { getThemeContext } from '$lib/themeContext';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import ChatWorkspaceShell from '../ChatWorkspaceShell.svelte';

	type SettingsLinkRow = {
		href: string;
		icon: typeof User;
		label: string;
		meta?: string;
		away?: boolean;
	};

	const account = getAccountContext();
	let { data } = $props();
	const guess = () => data.phone;
	const phone = phoneView(guess());
	const themeCtx = getThemeContext();
	let drawerOpen = $state(false);

	$effect(() => {
		if (!phone.current) void goto('/settings/general', { replaceState: true });
	});

	const resolvedTheme = $derived<'dark' | 'light'>(
		(themeCtx?.theme ?? data.theme) === 'light' || (themeCtx?.theme ?? data.theme) === 'dark'
			? ((themeCtx?.theme ?? data.theme) as 'dark' | 'light')
			: browser && window.matchMedia('(prefers-color-scheme: light)').matches
				? 'light'
				: 'dark',
	);

	function toggleTheme() {
		const next = resolvedTheme === 'dark' ? 'light' : 'dark';
		if (themeCtx) void themeCtx.changeTheme(next);
	}

	const initials = $derived(
		data.person.name
			.split(/\s+/)
			.filter(Boolean)
			.slice(0, 2)
			.map((p) => p.charAt(0).toUpperCase())
			.join('') || 'N',
	);

	const usagePct = $derived(
		data.usage ? Math.max(0, Math.min(100, Math.round(data.usage.card.used * 100))) : 0,
	);

	const groups = $derived<{ label: string; rows: SettingsLinkRow[] }[]>([
		{
			label: m.settings_account(),
			rows: [
				{ href: '/settings/general', icon: User, label: m.settings_account() },
				{ href: '/settings/preferences', icon: Settings2, label: m.settings_preferences() },
				{ href: '/settings/notifications', icon: Bell, label: m.settings_notifications() },
			],
		},
		{
			label: m.settings_ai(),
			rows: [
				{ href: '/settings/crew', icon: Users, label: m.settings_crew() },
				{ href: '/settings/skills', icon: Lightbulb, label: m.skill_title() },
				{ href: '/settings/memory', icon: Brain, label: m.settings_memory_short() },
				{ href: '/settings/connections', icon: Plug, label: m.settings_connections() },
				{ href: '/settings/models', icon: Cpu, label: m.settings_models_keys() },
			],
		},
		{
			label: m.settings_workspace(),
			rows: [
				{ href: '/settings/workspaces', icon: Building2, label: m.settings_workspace_settings() },
				{ href: '/settings/legal', icon: Scale, label: m.settings_legal() },
			],
		},
		{
			label: m.account_help(),
			rows: [
				{ href: '/docs', icon: BookOpen, label: m.account_docs(), away: true },
				{ href: '/settings/help', icon: HelpCircle, label: m.account_help() },
				...(data.community ? [{ href: data.community, icon: Users, label: m.account_community(), away: true }] : []),
			],
		},
	]);

	const detail = $derived(data.person.username ? m.phone_you_detail({ username: data.person.username }) : m.settings_profile());
</script>

<svelte:head><title>{m.nav_settings()} · {m.app_name()}</title></svelte:head>

{#if phone.current}
	<ChatWorkspaceShell
		theme={data.theme}
		personName={data.person.name}
		recents={data.recents}
		unread={data.unread}
		usage={data.usage}
		crew={data.crew.rows}
		bind:drawerOpen
	>
		<div class="ms-root">
			<header class="ms-head">
				<button
					type="button"
					class="ms-glass"
					aria-label={m.inbox_open_navigation()}
					onclick={() => (drawerOpen = true)}
				>
					<Icon icon={PanelLeftOpen} size={18} />
					{#if data.unread > 0}
						<span class="ms-dot" aria-label={m.inbox_waiting({ count: data.unread })}></span>
					{/if}
				</button>
				<h1 class="ms-title">{m.nav_settings()}</h1>
				<button
					type="button"
					class="ms-glass"
					aria-label={resolvedTheme === 'dark' ? m.home_nav_theme_light() : m.home_nav_theme_dark()}
					onclick={toggleTheme}
				>
					<Icon icon={resolvedTheme === 'dark' ? Sun : Moon} size={18} />
				</button>
			</header>

			<div class="ms-scroll" data-nv-scroll>
				<div class="ms-stack">
					<a href="/settings/profile" class="ms-profile">
						{#if data.person.avatar}
							<img src={data.person.avatar} alt="" class="ms-avatar-img" />
						{:else}
							<span class="ms-avatar">{initials}</span>
						{/if}
						<span class="ms-profile-copy">
							<span class="ms-profile-name">{data.person.name}</span>
							<span class="ms-profile-sub">{detail}</span>
						</span>
						<span class="ms-chev"><Icon icon={ChevronRight} size={16} /></span>
					</a>

					{#if data.usage}
						<a href="/settings/plan" class="ms-plan">
							<div class="ms-plan-top">
								<span class="ms-plan-name">
									<Icon icon={Sparkles} size={14} />
									<span>{data.usage.card.plan}</span>
								</span>
								<span class="ms-plan-link">{m.settings_plan()}</span>
							</div>
							<span
								class="ms-plan-track"
								role="meter"
								aria-valuenow={usagePct}
								aria-valuemin={0}
								aria-valuemax={100}
								aria-label={data.usage.card.plan}
							>
								<span class="ms-plan-fill" style:transform={`scaleX(${usagePct / 100})`}></span>
							</span>
							<span class="ms-plan-cap">{data.usage.card.caption}</span>
						</a>
					{/if}

					{#each groups as group (group.label)}
						<section class="ms-group" aria-label={group.label}>
							<h2 class="ms-group-label">{group.label}</h2>
							<div class="ms-card">
								{#each group.rows as row (row.href)}
									<a href={row.href} class="ms-row" target={row.away ? '_blank' : undefined} rel={row.away ? 'noreferrer' : undefined}>
										<span class="ms-row-ic"><Icon icon={row.icon} size={18} /></span>
										<span class="ms-row-label">{row.label}</span>
										{#if row.meta}
											<span class="ms-row-meta">{row.meta}</span>
										{/if}
										<span class="ms-chev"><Icon icon={ChevronRight} size={15} /></span>
									</a>
								{/each}
							</div>
						</section>
					{/each}

					<button type="button" class="ms-logout" onclick={() => account?.signOut()}>
						<Icon icon={LogOut} size={18} />
						<span>{m.settings_logout()}</span>
					</button>
				</div>
			</div>
		</div>
	</ChatWorkspaceShell>
{/if}

<style>
	.ms-root {
		position: relative;
		display: flex;
		flex: 1;
		min-height: 0;
		flex-direction: column;
		overflow: hidden;
		background: var(--nv-bg);
	}

	.ms-head {
		position: absolute;
		top: 0;
		inset-inline: 0;
		z-index: 20;
		display: grid;
		grid-template-columns: 1fr auto 1fr;
		align-items: center;
		gap: 8px;
		padding: calc(10px + env(safe-area-inset-top, 0px)) 14px 14px;
		background: linear-gradient(
			to bottom,
			var(--nv-bg) 55%,
			color-mix(in oklab, var(--nv-bg) 0%, transparent) 100%
		);
		pointer-events: none;
	}

	.ms-head > * {
		pointer-events: auto;
	}

	.ms-head > :first-child {
		justify-self: start;
	}

	.ms-head > :last-child {
		justify-self: end;
	}

	.ms-title {
		margin: 0;
		justify-self: center;
		font-size: 16px;
		font-weight: 600;
		letter-spacing: -0.02em;
		color: var(--nv-text);
	}

	.ms-glass {
		position: relative;
		width: 42px;
		height: 42px;
		border-radius: 999px;
		border: 1px solid color-mix(in oklab, var(--nv-border-strong) 80%, transparent);
		background: color-mix(in oklab, var(--nv-surface) 84%, transparent);
		backdrop-filter: blur(14px);
		-webkit-backdrop-filter: blur(14px);
		color: var(--nv-text);
		display: inline-flex;
		align-items: center;
		justify-content: center;
		cursor: pointer;
		box-shadow: var(--nv-shadow-sm);
		-webkit-tap-highlight-color: transparent;
		transition: transform var(--nv-dur-fast) ease;
	}

	.ms-glass:active {
		transform: scale(0.94);
	}

	.ms-dot {
		position: absolute;
		top: 7px;
		right: 7px;
		width: 8px;
		height: 8px;
		border-radius: 999px;
		background: var(--nv-accent);
		box-shadow: 0 0 0 2px var(--nv-surface);
	}

	.ms-scroll {
		flex: 1;
		min-height: 0;
		overflow-y: auto;
		overscroll-behavior-y: contain;
		padding: calc(70px + env(safe-area-inset-top, 0px)) 14px calc(28px + env(safe-area-inset-bottom, 0px));
	}

	.ms-stack {
		display: flex;
		flex-direction: column;
		gap: 18px;
	}

	.ms-profile {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 14px;
		border-radius: 18px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		text-decoration: none;
		color: var(--nv-text);
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease;
	}

	.ms-profile:active {
		background: var(--nv-surface-2);
	}

	.ms-avatar,
	.ms-avatar-img {
		width: 44px;
		height: 44px;
		border-radius: 999px;
		flex-shrink: 0;
	}

	.ms-avatar {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		background: var(--nv-surface-2);
		border: 1px solid var(--nv-border-strong);
		font-size: 14px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.ms-avatar-img {
		object-fit: cover;
	}

	.ms-profile-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.ms-profile-name {
		font-size: 15.5px;
		font-weight: 600;
		color: var(--nv-text);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ms-profile-sub {
		font-size: 13px;
		color: var(--nv-text-3);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ms-plan {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 14px;
		border-radius: 18px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		text-decoration: none;
		color: var(--nv-text);
	}

	.ms-plan-top {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.ms-plan-name {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		font-size: 14px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.ms-plan-link {
		font-size: 12.5px;
		font-weight: 500;
		color: var(--nv-accent-text);
	}

	.ms-plan-track {
		display: block;
		width: 100%;
		height: 5px;
		border-radius: 999px;
		background: var(--nv-surface-2);
		overflow: hidden;
	}

	.ms-plan-fill {
		display: block;
		width: 100%;
		height: 100%;
		border-radius: inherit;
		background: var(--nv-accent);
		transform-origin: left center;
	}

	.ms-plan-cap {
		font-size: 12.5px;
		color: var(--nv-text-3);
	}

	.ms-group {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.ms-group-label {
		margin: 0;
		padding: 0 6px;
		font-size: 12px;
		font-weight: 600;
		letter-spacing: 0.01em;
		color: var(--nv-text-3);
	}

	.ms-card {
		display: flex;
		flex-direction: column;
		overflow: hidden;
		border-radius: 18px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.ms-row {
		display: flex;
		align-items: center;
		gap: 12px;
		min-height: 52px;
		padding: 10px 14px;
		text-decoration: none;
		color: var(--nv-text);
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease;
	}

	.ms-row + .ms-row {
		border-top: 1px solid var(--nv-border);
	}

	.ms-row:active {
		background: var(--nv-surface-2);
	}

	.ms-row-ic {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 22px;
		flex-shrink: 0;
		color: var(--nv-text-2);
	}

	.ms-row-label {
		flex: 1;
		min-width: 0;
		font-size: 15px;
		font-weight: 500;
		color: var(--nv-text);
	}

	.ms-row-meta {
		font-family: var(--nv-font-mono);
		font-size: 12px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.ms-chev {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-text-3);
	}

	.ms-logout {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 8px;
		width: 100%;
		min-height: 50px;
		padding: 0 16px;
		border-radius: 16px;
		border: 1px solid color-mix(in oklab, var(--nv-danger) 30%, var(--nv-border));
		background: var(--nv-surface);
		color: var(--nv-danger);
		font-size: 15px;
		font-weight: 600;
		cursor: pointer;
		touch-action: manipulation;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	.ms-logout:active {
		background: var(--nv-surface-2);
		transform: scale(0.99);
	}
</style>
