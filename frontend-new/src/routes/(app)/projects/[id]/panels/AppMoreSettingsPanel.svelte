<script lang="ts">
	import { Check, Copy } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type {
		ProjectAnalyticsMode,
		ProjectGeneralSettings,
		ProjectNotificationPrefs,
	} from '$lib/adapters/api';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import Switch from '$lib/ui/primitives/Switch.svelte';

	type SectionId = 'general' | 'permissions' | 'notifications' | 'export' | 'transfer' | 'security' | 'danger';

	type Props = {
		data: ProjectGeneralSettings | null;
		loading: boolean;
		failed: boolean;
		saving: boolean;
		canEdit: boolean;
		canAdmin: boolean;
		published: boolean;
		onretry: () => void;
		onsave: (patch: {
			name?: string;
			slug?: string;
			show_nomi_badge?: boolean;
			analytics_mode?: ProjectAnalyticsMode;
			notification_prefs?: ProjectNotificationPrefs;
		}) => Promise<boolean>;
		onopenpermissions: () => void;
		onopenexport: () => void;
		onopentransfer: () => void;
		onopensecrets: () => void;
		onopendomain: () => void;
		onopentakedown: () => void;
		onopendelete: () => void;
	};

	let {
		data,
		loading,
		failed,
		saving,
		canEdit,
		canAdmin,
		published,
		onretry,
		onsave,
		onopenpermissions,
		onopenexport,
		onopentransfer,
		onopensecrets,
		onopendomain,
		onopentakedown,
		onopendelete,
	}: Props = $props();

	let section = $state<SectionId>('general');
	let draftName = $state('');
	let draftSlug = $state('');
	let draftBadge = $state(true);
	let draftAnalytics = $state<ProjectAnalyticsMode>('on');
	let draftNotif = $state<ProjectNotificationPrefs>({
		deploy_alerts: true,
		crew_questions: true,
		seo_audit_alerts: false,
	});
	let hydratedId = $state<string | null>(null);
	let copiedId = $state(false);

	$effect(() => {
		if (data && hydratedId !== data.id) {
			hydratedId = data.id ?? 'hydrated';
			draftName = data.name ?? '';
			draftSlug = data.slug ?? '';
			draftBadge = data.show_nomi_badge ?? true;
			draftAnalytics = data.analytics_mode ?? 'on';
			draftNotif = {
				deploy_alerts: data.notification_prefs?.deploy_alerts ?? true,
				crew_questions: data.notification_prefs?.crew_questions ?? true,
				seo_audit_alerts: data.notification_prefs?.seo_audit_alerts ?? false,
			};
		}
	});

	const navItems = $derived<Array<{ id: SectionId; label: string }>>([
		{ id: 'general', label: m.settings_nav_general() },
		{ id: 'permissions', label: m.settings_nav_permissions() },
		{ id: 'notifications', label: m.settings_nav_notifications() },
		{ id: 'export', label: m.settings_nav_export() },
		{ id: 'transfer', label: m.settings_nav_transfer() },
		{ id: 'security', label: m.settings_nav_security() },
		{ id: 'danger', label: m.settings_nav_danger() },
	]);

	const generalDirty = $derived(
		Boolean(
			data &&
				((draftName ?? '').trim() !== (data.name ?? '') ||
					(draftSlug ?? '').trim() !== (data.slug ?? '') ||
					draftBadge !== (data.show_nomi_badge ?? true) ||
					draftAnalytics !== (data.analytics_mode ?? 'on')),
		),
	);

	const notifDirty = $derived(
		Boolean(
			data &&
				(draftNotif.deploy_alerts !== (data.notification_prefs?.deploy_alerts ?? true) ||
					draftNotif.crew_questions !== (data.notification_prefs?.crew_questions ?? true) ||
					draftNotif.seo_audit_alerts !== (data.notification_prefs?.seo_audit_alerts ?? false)),
		),
	);

	async function copyAppId() {
		if (!data) return;
		await navigator.clipboard?.writeText(data.id).catch(() => undefined);
		copiedId = true;
		setTimeout(() => (copiedId = false), 1800);
	}

	async function saveGeneral() {
		if (!data) return;
		await onsave({
			name: draftName.trim(),
			slug: draftSlug.trim(),
			show_nomi_badge: draftBadge,
			analytics_mode: draftAnalytics,
		});
	}

	async function saveNotifications() {
		await onsave({ notification_prefs: { ...draftNotif } });
	}
</script>

<div class="ms-root">
	{#if loading && !data}
		<div class="ms-loading">
			<Skeleton shape="line" width="180px" height="20px" />
			<Skeleton shape="card" height="180px" />
		</div>
	{:else if failed && !data}
		<StateBanner
			kind="error"
			title={m.settings_app_save_failed()}
			detail={m.files_try_again()}
			actionLabel={m.files_try_again()}
			onAction={onretry}
		/>
	{:else if data}
		<div class="ms-layout">
			<nav class="ms-nav" aria-label={m.ws_tool_more()}>
				{#each navItems as item (item.id)}
					<button
						type="button"
						class="ms-nav-btn"
						data-active={section === item.id}
						data-danger={item.id === 'danger'}
						onclick={() => (section = item.id)}
					>
						{item.label}
					</button>
				{/each}
			</nav>

			<div class="ms-content">
				{#if section === 'general'}
					<div class="ms-head">
						<h2 class="ms-title">{m.settings_nav_general()}</h2>
						<p class="ms-sub">{m.settings_general_sub()}</p>
					</div>

					<section class="ms-section">
						<h3 class="ms-section-title">{m.settings_app_details()}</h3>
						<div class="ms-card">
							<div class="ms-row">
								<div class="ms-row-copy">
									<span class="ms-label">{m.settings_app_name()}</span>
								</div>
								<div class="ms-row-control">
									<Input placeholder={m.settings_app_name()} disabled={!canEdit} bind:value={draftName} />
								</div>
							</div>

							<div class="ms-row">
								<div class="ms-row-copy">
									<span class="ms-label">{m.settings_app_slug()}</span>
									<span class="ms-hint">{m.settings_app_slug_hint()}</span>
								</div>
								<div class="ms-row-control">
									<Input placeholder={m.settings_app_slug()} disabled={!canEdit} bind:value={draftSlug} />
								</div>
							</div>

							<div class="ms-row">
								<div class="ms-row-copy">
									<span class="ms-label">{m.settings_app_id()}</span>
									<span class="ms-hint">{m.settings_app_id_hint()}</span>
								</div>
								<div class="ms-row-control ms-id-control">
									<code class="ms-code-id">{data.id}</code>
									<Button variant="secondary" size="sm" ariaLabel={m.reply_copy_short()} onclick={() => void copyAppId()}>
										<Icon icon={copiedId ? Check : Copy} size={14} />
									</Button>
								</div>
							</div>
						</div>
					</section>

					<section class="ms-section">
						<h3 class="ms-section-title">{m.settings_published_app()}</h3>
						<div class="ms-card">
							<div class="ms-row">
								<div class="ms-row-copy">
									<div class="ms-label-row">
										<span class="ms-label">{m.settings_nomi_badge()}</span>
										{#if !data.can_hide_badge}
											<Badge tone="neutral">Pro</Badge>
										{/if}
									</div>
									<span class="ms-hint">{m.settings_nomi_badge_hint()}</span>
								</div>
								<Switch
									checked={draftBadge}
									label={m.settings_nomi_badge()}
									disabled={!canEdit || (!data.can_hide_badge && draftBadge)}
									onchange={(next) => (draftBadge = next)}
								/>
							</div>

							<div class="ms-row ms-row-top">
								<div class="ms-row-copy">
									<span class="ms-label">{m.settings_analytics_label()}</span>
								</div>
								<div class="ms-radio-group" role="radiogroup" aria-label={m.settings_analytics_label()}>
									<label class="ms-radio-opt">
										<input
											type="radio"
											name="analytics-mode"
											value="on"
											checked={draftAnalytics === 'on'}
											disabled={!canEdit}
											onchange={() => (draftAnalytics = 'on')}
										/>
										<span class="ms-radio-copy">
											<span class="ms-label">{m.settings_analytics_on()}</span>
											<span class="ms-hint">{m.settings_analytics_on_hint()}</span>
										</span>
									</label>
									<label class="ms-radio-opt">
										<input
											type="radio"
											name="analytics-mode"
											value="gdpr"
											checked={draftAnalytics === 'gdpr'}
											disabled={!canEdit}
											onchange={() => (draftAnalytics = 'gdpr')}
										/>
										<span class="ms-radio-copy">
											<span class="ms-label">{m.settings_analytics_gdpr()}</span>
											<span class="ms-hint">{m.settings_analytics_gdpr_hint()}</span>
										</span>
									</label>
									<label class="ms-radio-opt">
										<input
											type="radio"
											name="analytics-mode"
											value="off"
											checked={draftAnalytics === 'off'}
											disabled={!canEdit}
											onchange={() => (draftAnalytics = 'off')}
										/>
										<span class="ms-radio-copy">
											<span class="ms-label">{m.settings_analytics_off()}</span>
											<span class="ms-hint">{m.settings_analytics_off_hint()}</span>
										</span>
									</label>
								</div>
							</div>
						</div>
					</section>

					{#if canEdit}
						<div class="ms-actions">
							<Button
								variant="primary"
								size="sm"
								disabled={saving || !generalDirty}
								onclick={() => void saveGeneral()}
							>
								{saving ? m.personalize_saving() : m.personalize_save()}
							</Button>
						</div>
					{/if}
				{:else if section === 'notifications'}
					<div class="ms-head">
						<h2 class="ms-title">{m.settings_nav_notifications()}</h2>
						<p class="ms-sub">{m.settings_notif_sub()}</p>
					</div>
					<div class="ms-card">
						<div class="ms-row">
							<div class="ms-row-copy">
								<span class="ms-label">{m.settings_notif_deploy()}</span>
								<span class="ms-hint">{m.settings_notif_deploy_hint()}</span>
							</div>
							<Switch
								checked={draftNotif.deploy_alerts}
								label={m.settings_notif_deploy()}
								disabled={!canEdit}
								onchange={(v) => (draftNotif = { ...draftNotif, deploy_alerts: v })}
							/>
						</div>
						<div class="ms-row">
							<div class="ms-row-copy">
								<span class="ms-label">{m.settings_notif_crew()}</span>
								<span class="ms-hint">{m.settings_notif_crew_hint()}</span>
							</div>
							<Switch
								checked={draftNotif.crew_questions}
								label={m.settings_notif_crew()}
								disabled={!canEdit}
								onchange={(v) => (draftNotif = { ...draftNotif, crew_questions: v })}
							/>
						</div>
						<div class="ms-row">
							<div class="ms-row-copy">
								<span class="ms-label">{m.settings_notif_seo()}</span>
								<span class="ms-hint">{m.settings_notif_seo_hint()}</span>
							</div>
							<Switch
								checked={draftNotif.seo_audit_alerts}
								label={m.settings_notif_seo()}
								disabled={!canEdit}
								onchange={(v) => (draftNotif = { ...draftNotif, seo_audit_alerts: v })}
							/>
						</div>
					</div>
					{#if canEdit}
						<div class="ms-actions">
							<Button
								variant="primary"
								size="sm"
								disabled={saving || !notifDirty}
								onclick={() => void saveNotifications()}
							>
								{saving ? m.personalize_saving() : m.personalize_save()}
							</Button>
						</div>
					{/if}
				{:else if section === 'permissions'}
					<div class="ms-head">
						<h2 class="ms-title">{m.settings_nav_permissions()}</h2>
						<p class="ms-sub">{m.settings_sec_permissions_hint()}</p>
					</div>
					<div class="ms-card">
						<div class="ms-row">
							<div class="ms-row-copy">
								<span class="ms-label">{m.settings_nav_permissions()}</span>
								<span class="ms-hint">{m.settings_sec_permissions_hint()}</span>
							</div>
							<Button variant="secondary" size="sm" onclick={onopenpermissions}>
								{m.projects_phone_workspace_settings()}
							</Button>
						</div>
					</div>
				{:else if section === 'export'}
					<div class="ms-head">
						<h2 class="ms-title">{m.settings_nav_export()}</h2>
						<p class="ms-sub">{m.settings_sec_export_hint()}</p>
					</div>
					<div class="ms-card">
						<div class="ms-row">
							<div class="ms-row-copy">
								<span class="ms-label">{m.workspace_export()}</span>
								<span class="ms-hint">{m.settings_sec_export_hint()}</span>
							</div>
							<Button variant="secondary" size="sm" onclick={onopenexport}>
								{m.workspace_export()}
							</Button>
						</div>
					</div>
				{:else if section === 'transfer'}
					<div class="ms-head">
						<h2 class="ms-title">{m.settings_nav_transfer()}</h2>
						<p class="ms-sub">{m.projects_phone_move_sub()}</p>
					</div>
					<div class="ms-card">
						<div class="ms-row">
							<div class="ms-row-copy">
								<span class="ms-label">{m.settings_nav_transfer()}</span>
								<span class="ms-hint">{m.projects_phone_move_sub()}</span>
							</div>
							<Button variant="secondary" size="sm" disabled={!canAdmin} onclick={onopentransfer}>
								{m.settings_nav_transfer()}
							</Button>
						</div>
					</div>
				{:else if section === 'security'}
					<div class="ms-head">
						<h2 class="ms-title">{m.settings_nav_security()}</h2>
						<p class="ms-sub">{m.settings_general_sub()}</p>
					</div>
					<div class="ms-card">
						<div class="ms-row">
							<div class="ms-row-copy">
								<span class="ms-label">{m.env_title()}</span>
								<span class="ms-hint">{m.settings_sec_secrets_hint()}</span>
							</div>
							<Button variant="secondary" size="sm" onclick={onopensecrets}>
								{m.env_title()}
							</Button>
						</div>
						<div class="ms-row">
							<div class="ms-row-copy">
								<span class="ms-label">{m.workspace_domain()}</span>
								<span class="ms-hint">{m.settings_sec_domain_hint()}</span>
							</div>
							<Button variant="secondary" size="sm" onclick={onopendomain}>
								{m.workspace_domain()}
							</Button>
						</div>
					</div>
				{:else}
					<div class="ms-head">
						<h2 class="ms-title">{m.settings_nav_danger()}</h2>
						<p class="ms-sub">{m.settings_general_sub()}</p>
					</div>
					<div class="ms-card ms-danger-card">
						{#if published}
							<div class="ms-row">
								<div class="ms-row-copy">
									<span class="ms-label">{m.settings_takedown()}</span>
									<span class="ms-hint">{m.settings_sec_takedown_hint()}</span>
								</div>
								<Button variant="danger" size="sm" disabled={!canAdmin} onclick={onopentakedown}>
									{m.settings_takedown()}
								</Button>
							</div>
						{/if}
						<div class="ms-row">
							<div class="ms-row-copy">
								<span class="ms-label">{m.projects_menu_delete()}</span>
								<span class="ms-hint">{m.settings_sec_delete_hint()}</span>
							</div>
							<Button variant="danger" size="sm" disabled={!canAdmin} onclick={onopendelete}>
								{m.projects_menu_delete()}
							</Button>
						</div>
					</div>
				{/if}
			</div>
		</div>
	{/if}
</div>

<style>
	.ms-root {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		color: var(--nv-text);
	}

	.ms-loading {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.ms-layout {
		display: grid;
		grid-template-columns: 180px minmax(0, 1fr);
		gap: 24px;
		align-items: start;
	}

	.ms-nav {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.ms-nav-btn {
		display: flex;
		align-items: center;
		width: 100%;
		min-height: 36px;
		padding: 0 12px;
		border: 1px solid transparent;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-2);
		font-size: var(--nv-text-md);
		font-family: inherit;
		text-align: start;
		cursor: pointer;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	.ms-nav-btn:hover {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.ms-nav-btn[data-active='true'] {
		background: var(--nv-surface-2);
		color: var(--nv-text);
		font-weight: 500;
	}

	.ms-nav-btn[data-danger='true'] {
		color: var(--nv-danger);
	}

	.ms-content {
		display: flex;
		flex-direction: column;
		gap: 20px;
		min-width: 0;
	}

	.ms-head {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.ms-title {
		margin: 0;
		font-size: var(--nv-text-lg);
		font-weight: 500;
		color: var(--nv-text);
	}

	.ms-sub {
		margin: 0;
		font-size: var(--nv-text-sm);
		color: var(--nv-text-3);
	}

	.ms-section {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.ms-section-title {
		margin: 0;
		font-size: var(--nv-text-md);
		font-weight: 500;
		color: var(--nv-text);
	}

	.ms-card {
		display: flex;
		flex-direction: column;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		overflow: hidden;
	}

	.ms-danger-card {
		border-color: color-mix(in oklab, var(--nv-danger) 30%, var(--nv-border));
	}

	.ms-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
		padding: 16px;
		border-bottom: 1px solid var(--nv-border);
	}

	.ms-row:last-child {
		border-bottom: 0;
	}

	.ms-row-top {
		align-items: flex-start;
	}

	.ms-row-copy {
		display: flex;
		flex-direction: column;
		gap: 4px;
		min-width: 0;
		flex: 1;
	}

	.ms-label-row {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.ms-label {
		font-size: var(--nv-text-md);
		font-weight: 500;
		color: var(--nv-text);
	}

	.ms-hint {
		font-size: var(--nv-text-sm);
		color: var(--nv-text-3);
		line-height: 1.45;
	}

	.ms-row-control {
		width: 260px;
		max-width: 100%;
		flex-shrink: 0;
	}

	.ms-id-control {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.ms-code-id {
		flex: 1;
		min-width: 0;
		padding: 6px 10px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-sm);
		background: var(--nv-bg);
		color: var(--nv-text-2);
		font-family: var(--nv-font-mono);
		font-size: var(--nv-text-sm);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ms-radio-group {
		display: flex;
		flex-direction: column;
		gap: 12px;
		width: 260px;
		max-width: 100%;
		flex-shrink: 0;
	}

	.ms-radio-opt {
		display: flex;
		align-items: flex-start;
		gap: 8px;
		cursor: pointer;
	}

	.ms-radio-opt input {
		margin-top: 4px;
		accent-color: var(--nv-accent);
	}

	.ms-radio-copy {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.ms-actions {
		display: flex;
		justify-content: flex-end;
	}

	@container (max-width: 680px) {
		.ms-layout {
			grid-template-columns: 1fr;
			gap: 16px;
		}

		.ms-nav {
			flex-direction: row;
			overflow-x: auto;
			padding-bottom: 4px;
		}

		.ms-nav-btn {
			width: auto;
			white-space: nowrap;
			flex-shrink: 0;
		}

		.ms-row {
			flex-direction: column;
			align-items: stretch;
			gap: 12px;
		}

		.ms-row-control,
		.ms-radio-group {
			width: 100%;
		}
	}
</style>
