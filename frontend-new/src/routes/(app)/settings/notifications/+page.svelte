<script lang="ts">
	import { invalidate } from '$lib/settings/popup.svelte';
	import { settingsAction } from '$lib/settings/action';
	import { m } from '$lib/paraglide/messages';
	import { phoneView } from '$lib/phone.svelte';
	import { getThemeContext } from '$lib/themeContext';
	import { parseQuiet, quietOptions, quietValue } from '$lib/settings/general';
	import { channelName, groupText, lockedReason, pruneSettledPending, typeText, withPendingNotifications, type PendingQuiet } from '$lib/settings/notifications';
	import type { NotificationChannel, NotificationSettings } from '$lib/server/notificationSettings';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Checkbox from '$lib/ui/primitives/Checkbox.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Switch from '$lib/ui/primitives/Switch.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import SettingsGroup from '$lib/ui/blocks/SettingsGroup.svelte';
	import SettingsScreen from '$lib/ui/blocks/SettingsScreen.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import BrowserPushRow from './BrowserPushRow.svelte';

	let { data } = $props();

	const PATH = '/settings/notifications';
	const CHANNELS: NotificationChannel[] = ['push', 'email', 'web'];
	const guess = () => data.phone;
	const phone = phoneView(guess());
	const themes = getThemeContext();
	const theme = $derived(themes?.theme ?? data.theme);

	let pendingChannels = $state<Record<string, boolean>>({});
	let savingChannels = $state<Record<string, boolean>>({});
	let pendingQuiet = $state<PendingQuiet>({ active: false, hours: null });
	let savingQuiet = $state(false);
	const channelSeq = new Map<string, number>();
	let quietSeq = 0;
	let refreshSeq = 0;
	const settings = $derived<NotificationSettings | null>(withPendingNotifications(data.settings, pendingChannels, pendingQuiet));

	const without = (all: Record<string, boolean>, cell: string) => Object.fromEntries(Object.entries(all).filter(([key]) => key !== cell));

	async function refresh() {
		const seq = ++refreshSeq;
		await invalidate('app:notification-settings');
		if (seq !== refreshSeq) return;
		pendingChannels = pruneSettledPending(pendingChannels, savingChannels);
		if (!savingQuiet) pendingQuiet = { active: false, hours: null };
	}

	async function change(key: string, channel: NotificationChannel, on: boolean) {
		const cell = `${key}:${channel}`;
		const seq = (channelSeq.get(cell) ?? 0) + 1;
		channelSeq.set(cell, seq);
		pendingChannels = { ...pendingChannels, [cell]: on };
		savingChannels = { ...savingChannels, [cell]: true };
		const answer = await settingsAction(PATH, 'channel', { category: key, channel, enabled: String(on) });
		const latest = channelSeq.get(cell) === seq;
		if (latest) savingChannels = without(savingChannels, cell);
		if (answer.ok) return void refresh();
		if (latest) pendingChannels = without(pendingChannels, cell);
		toasts.show({ kind: 'error', title: m.general_save_failed(), detail: answer.problem?.message });
	}

	let night = $derived(quietValue(settings?.quiet_hours ?? data.settings?.quiet_hours ?? { start: '22:00', end: '06:00' }));
	const nights = $derived(quietOptions(settings?.quiet_hours ?? null));
	async function setQuiet(on: boolean, value = night) {
		const seq = ++quietSeq;
		pendingQuiet = { active: true, hours: on ? parseQuiet(value) : null };
		savingQuiet = true;
		const answer = await settingsAction(PATH, 'quiet', { quiet: on ? value : 'off' });
		if (quietSeq === seq) savingQuiet = false;
		if (answer.ok) return void refresh();
		if (quietSeq === seq) pendingQuiet = { active: false, hours: null };
		toasts.show({ kind: 'error', title: m.general_save_failed(), detail: answer.problem?.message });
	}
</script>

<svelte:head><title>{m.settings_notifications()} · {m.app_name()}</title></svelte:head>

<SettingsScreen title={m.settings_notifications()} phone={phone.current} {theme} back={{ href: '/settings', label: m.settings_nav() }}>
	{#if settings}
		<SettingsGroup>
			<BrowserPushRow />
			<SettingRow title={m.general_quiet()} hint={m.notif_quiet_body()}>
				{#snippet control()}
					{#if settings.quiet_hours}<span class="nt-night"><Select ariaLabel={m.general_quiet()} options={nights} bind:value={night} onchange={(value) => setQuiet(true, value)} /></span>{/if}
					<Switch label={m.general_quiet()} checked={!!settings.quiet_hours} onchange={(on) => setQuiet(on)} />
				{/snippet}
			</SettingRow>
		</SettingsGroup>

		{#each settings.groups as group (group.key)}
			<section class="nt" aria-labelledby="nt-{group.key}">
				<div class="nt-line nt-head">
					<h2 id="nt-{group.key}">{groupText(group.key).name}</h2>
					{#each CHANNELS as channel (channel)}<span class="nt-cell" aria-hidden="true">{channelName(channel)}</span>{/each}
				</div>
				{#each group.types as type (type.key)}
					{@const text = typeText(type.key)}
					<div class="nt-line">
						<span class="nt-copy"><span class="nt-name">{text.name}</span><span class="nt-about">{lockedReason(type.key) ?? text.about}</span></span>
						{#each CHANNELS as channel (channel)}
							<span class="nt-cell">
								{#if type.channels.includes(channel)}
									<Checkbox
										checked={type[channel]}
										label={m.notif_cell_label({ type: text.name, channel: channelName(channel) })}
										disabled={type.locked.includes(channel)}
										onchange={(on) => void change(type.key, channel, on)}
									/>
								{/if}
							</span>
						{/each}
					</div>
				{/each}
			</section>
		{/each}
	{:else}
		<StateBanner kind="error" title={m.notif_unloaded()} actionLabel={m.action_retry()} onAction={() => void invalidate('app:notification-settings')} />
	{/if}
</SettingsScreen>

<style>
	.nt {
		display: flex;
		flex-direction: column;
	}

	.nt-line {
		display: grid;
		min-height: 56px;
		grid-template-columns: minmax(0, 1fr) repeat(3, 64px);
		align-items: center;
		padding: 8px 0;
		border-bottom: 1px solid var(--nv-border);
	}

	.nt-head {
		min-height: 32px;
		padding: 0 0 8px;
		font-size: 12.5px;
		color: var(--nv-text-3);
	}

	h2 {
		margin: 0;
		font-size: var(--nv-text-md);
		font-weight: var(--nv-weight-medium);
	}

	.nt-cell {
		display: flex;
		justify-content: center;
	}

	.nt-cell :global(.nv-check-label) {
		position: absolute;
		overflow: hidden;
		width: 1px;
		height: 1px;
		clip-path: inset(50%);
		white-space: nowrap;
	}

	.nt-copy {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 2px;
		padding-inline-end: 12px;
	}

	.nt-name {
		font-size: 13.5px;
		font-weight: var(--nv-weight-medium);
	}

	.nt-about {
		font-size: 12.5px;
		color: var(--nv-text-3);
	}

	.nt-night {
		width: 160px;
	}

	@media (max-width: 767px) {
		.nt-line {
			grid-template-columns: minmax(0, 1fr) repeat(3, 48px);
		}

		.nt-night {
			width: 144px;
		}
	}
</style>
