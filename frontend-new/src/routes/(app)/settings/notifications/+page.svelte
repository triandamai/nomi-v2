<script lang="ts">
	import { Info } from '@lucide/svelte';
	import { invalidate } from '$app/navigation';
	import { m } from '$lib/paraglide/messages';
	import { pageAction } from '$lib/pageAction';
	import { phoneView } from '$lib/phone.svelte';
	import { parseQuiet, quietOptions, quietValue } from '$lib/settings/general';
	import { channelName, channelsLine, groupText, lockedReason, pruneSettledPending, typeText, withPendingNotifications, type PendingQuiet } from '$lib/settings/notifications';
	import type { NotificationChannel, NotificationSettings, NotificationType } from '$lib/server/notificationSettings';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import CheckMark from '$lib/ds/inputs/CheckMark.svelte';
	import Select from '$lib/ds/inputs/Select.svelte';
	import Toggle from '$lib/ds/inputs/Toggle.svelte';
	import Tooltip from '$lib/ds/overlays/Tooltip.svelte';
	import SettingsGroup from '$lib/ds/settings/SettingsGroup.svelte';
	import SettingRow from '$lib/ds/settings/SettingRow.svelte';
	import SettingNote from '$lib/ds/settings/SettingNote.svelte';
	import PageToc from '$lib/ds/settings/PageToc.svelte';
	import PhoneBackBar from '$lib/ds/chrome/PhoneBackBar.svelte';
	import LargeTitle from '$lib/ds/chrome/LargeTitle.svelte';
	import PhoneSettingsGroup from '$lib/ds/settings/PhoneSettingsGroup.svelte';
	import BottomSheet from '$lib/ds/overlays/BottomSheet.svelte';
	import SheetOption from '$lib/ds/overlays/SheetOption.svelte';

	// Settings › Notifications (App / Settings / Notifications Efu1r, light Q8TDMs, the locked tooltip
	// YCPXX; phone m8Dfj and its sheet o0cjn5): each kind of notice with how it reaches the person, a
	// push, an email or Inbox ("Web"), as a table per group; channels that can't be switched off are
	// checked and dimmed, with the reason on the info mark; quiet hours at the foot. Every change saves
	// as it's made and goes back if it can't. Designed in Nomi.pen and built without a UX gate by the
	// owner's call (docs/ux/bypass-log.md).
	let { data } = $props();

	const CHANNELS: NotificationChannel[] = ['push', 'email', 'web'];
	let pendingChannels = $state<Record<string, boolean>>({});
	let savingChannels = $state<Record<string, boolean>>({});
	let pendingQuiet = $state<PendingQuiet>({ active: false, hours: null });
	let savingQuiet = $state(false);
	const channelSeq = new Map<string, number>();
	let quietSeq = 0;
	let refreshSeq = 0;

	let settings = $derived<NotificationSettings | null>(withPendingNotifications(data.settings, pendingChannels, pendingQuiet));

	async function refresh() {
		const seq = ++refreshSeq;
		await invalidate('app:notification-settings');
		if (seq !== refreshSeq) return;
		pendingChannels = pruneSettledPending(pendingChannels, savingChannels);
		if (!savingQuiet) pendingQuiet = { active: false, hours: null };
	}

	async function change(key: string, channel: NotificationChannel, on: boolean) {
		if (!settings) return;
		const cell = `${key}:${channel}`;
		const seq = (channelSeq.get(cell) ?? 0) + 1;
		channelSeq.set(cell, seq);
		pendingChannels = { ...pendingChannels, [cell]: on };
		savingChannels = { ...savingChannels, [cell]: true };
		const result = await pageAction('/settings/notifications', 'channel', { category: key, channel, enabled: String(on) });
		if (channelSeq.get(cell) === seq) {
			const { [cell]: _, ...restSaving } = savingChannels;
			savingChannels = restSaving;
		}
		if (result.ok) return void refresh();
		if (channelSeq.get(cell) === seq) {
			const { [cell]: _, ...restPending } = pendingChannels;
			pendingChannels = restPending;
		}
		toasts.show({ kind: 'error', title: m.general_save_failed(), detail: result.message });
	}

	// Quiet hours: the night the select shows, the saved one or the pen's 22:00–06:00 while off.
	let night = $derived(quietValue(settings?.quiet_hours ?? data.settings?.quiet_hours ?? { start: '22:00', end: '06:00' }));
	const nights = $derived(quietOptions(settings?.quiet_hours ?? null));
	async function setQuiet(on: boolean, value = night) {
		if (!settings) return;
		const seq = ++quietSeq;
		pendingQuiet = { active: true, hours: on ? parseQuiet(value) : null };
		savingQuiet = true;
		const result = await pageAction('/settings/notifications', 'quiet', { quiet: on ? value : 'off' });
		if (quietSeq === seq) savingQuiet = false;
		if (result.ok) return void refresh();
		if (quietSeq === seq) pendingQuiet = { active: false, hours: null };
		toasts.show({ kind: 'error', title: m.general_save_failed(), detail: result.message });
	}

	const groups = $derived([...(settings?.groups ?? []).map((group) => ({ href: `#${group.key}`, label: groupText(group.key).name })), { href: '#quiet', label: m.general_quiet() }]);
	let scroller: HTMLElement | undefined = $state();
	let active = $state('#projects');
	function follow() {
		if (!scroller) return;
		const top = scroller.getBoundingClientRect().top + 96;
		const passed = groups.filter((group) => (document.querySelector(group.href)?.getBoundingClientRect().top ?? Infinity) <= top);
		active = passed.at(-1)?.href ?? groups[0]?.href ?? '';
	}

	// On a phone each type is a row naming its channels; tapping it opens a sheet of switches.
	const guess = () => data.phone;
	const phone = phoneView(guess());
	let sheetKey = $state<string | null>(null);
	let quietSheet = $state(false);
	const sheetType = $derived<NotificationType | undefined>(settings?.groups.flatMap((group) => group.types).find((type) => type.key === sheetKey));
	const CHANNEL_LINE: Record<NotificationChannel, () => string> = { push: m.notif_channel_push, email: m.notif_channel_email, web: m.notif_channel_web };
	const quietLine = $derived(settings?.quiet_hours ? `${settings.quiet_hours.start}–${settings.quiet_hours.end}` : m.phone_general_off());
</script>

<svelte:head><title>{m.settings_notifications()} · {m.app_name()}</title></svelte:head>

{#if phone.current}
	<div class="h-full overflow-y-auto">
		<PhoneBackBar label={m.nav_you()} href="/settings" />
		<LargeTitle title={m.settings_notifications()} />
		<div class="flex flex-col gap-5 px-4 pt-1 pb-8">
			{#if settings}
				{#each settings.groups as group (group.key)}
					<PhoneSettingsGroup
						label={groupText(group.key).name}
						rows={group.types.map((type) => ({ key: type.key, label: typeText(type.key).name, sub: channelsLine(type), onclick: () => (sheetKey = type.key) }))}
					/>
				{/each}
				<PhoneSettingsGroup label={m.general_quiet()} rows={[{ key: 'quiet', label: m.general_quiet(), sub: m.notif_quiet_body(), meta: quietLine, mono: !!settings.quiet_hours, onclick: () => (quietSheet = true) }]} />
			{:else}
				<p class="px-1 text-phone-sm text-text-3">{m.notif_unloaded()}</p>
			{/if}
		</div>
	</div>
	<BottomSheet open={!!sheetType} title={sheetType ? typeText(sheetType.key).name : ''} subtitle={sheetType ? typeText(sheetType.key).about : undefined} onclose={() => (sheetKey = null)}>
		{#if sheetType}
			<div class="px-4 pb-4">
				<PhoneSettingsGroup
					label={m.settings_notifications()}
					rows={sheetType.channels.map((channel) =>
						sheetType!.locked.includes(channel)
							? { key: channel, label: channelName(channel), sub: CHANNEL_LINE[channel](), meta: m.notif_always_on() }
							: { key: channel, label: channelName(channel), sub: CHANNEL_LINE[channel](), toggle: { checked: sheetType![channel], onchange: (on: boolean) => change(sheetType!.key, channel, on) } },
					)}
				/>
				{#if lockedReason(sheetType.key)}<p class="px-1 pt-2 text-phone-sm text-text-3">{lockedReason(sheetType.key)}</p>{/if}
			</div>
		{/if}
	</BottomSheet>
	<BottomSheet open={quietSheet} title={m.general_quiet()} subtitle={m.phone_general_quiet_sub()} onclose={() => (quietSheet = false)}>
		<SheetOption label={m.phone_general_off()} chosen={!settings?.quiet_hours} onclick={() => ((quietSheet = false), setQuiet(false))} />
		{#each nights as option (option.value)}
			<SheetOption label={option.label} chosen={!!settings?.quiet_hours && option.value === night} onclick={() => ((quietSheet = false), (night = option.value), setQuiet(true, option.value))} />
		{/each}
	</BottomSheet>
{:else}
	<div bind:this={scroller} onscroll={follow} class="h-full overflow-y-auto">
		<div class="flex gap-14 px-4 pt-8 pb-10 lg:px-12">
			<div class="flex max-w-220 min-w-0 flex-1 flex-col gap-8">
				<header class="flex flex-col gap-1.5">
					<h1 class="text-display font-medium tracking-display text-text">{m.settings_notifications()}</h1>
					<p class="text-body text-text-2">{m.notif_intro()}</p>
				</header>

				{#if settings}
					{#each settings.groups as group (group.key)}
						<section id={group.key} aria-labelledby="{group.key}-title" class="flex scroll-mt-6 flex-col gap-2">
							<div class="flex items-end gap-3.5 border-b border-border pb-1.75">
								<div class="flex min-w-0 flex-1 flex-col gap-0.5">
									<h2 id="{group.key}-title" class="text-body font-medium text-text">{groupText(group.key).name}</h2>
									<p class="text-caption text-text-3">{groupText(group.key).about}</p>
								</div>
								{#each CHANNELS as channel (channel)}
									<span aria-hidden="true" class="w-16 text-center text-ui font-medium text-text">{channelName(channel)}</span>
								{/each}
							</div>
							<ul class="flex flex-col">
								{#each group.types as type (type.key)}
									{@const text = typeText(type.key)}
									{@const reason = lockedReason(type.key)}
									<li class="flex items-center gap-3.5 border-b border-border pt-3 pb-2.75 last:border-b-0">
										<div class="flex min-w-0 flex-1 flex-col gap-0.5">
											<span class="flex items-center gap-1.5 text-ui font-medium text-text">
												{text.name}
												{#if reason}
													<Tooltip label={reason}>
														{#snippet children(described)}
															<button type="button" aria-label={reason} {...described} class="inline-flex cursor-default rounded-xs text-text-3 outline-offset-2 focus-visible:outline-2 focus-visible:outline-focus"><Icon icon={Info} size={13} /></button>
														{/snippet}
													</Tooltip>
												{/if}
											</span>
											<span class="text-caption text-text-3">{text.about}</span>
										</div>
										{#each CHANNELS as channel (channel)}
											<span class="flex w-16 justify-center">
												{#if type.channels.includes(channel)}
													{@const locked = type.locked.includes(channel)}
													<span class={['inline-flex', locked && 'opacity-40']}>
														<CheckMark
															checked={type[channel]}
															disabled={locked || Boolean(savingChannels[`${type.key}:${channel}`])}
															aria-label={m.notif_cell_label({ type: text.name, channel: channelName(channel) })}
															onchange={(on) => change(type.key, channel, on)}
														/>
													</span>
												{:else}
													<span aria-hidden="true" class="text-ui text-text-3">—</span>
												{/if}
											</span>
										{/each}
									</li>
								{/each}
							</ul>
						</section>
					{/each}

					<SettingsGroup id="quiet" title={m.general_quiet()} description={m.notif_quiet_body()}>
						<SettingRow
							title={m.general_quiet()}
							description={settings.quiet_hours ? m.general_quiet_on({ range: `${settings.quiet_hours.start}–${settings.quiet_hours.end}` }) : m.general_quiet_off()}
						>
							{#snippet control()}
								<span class="flex w-30 max-w-full">
									<Select label={m.general_quiet()} options={nights} bind:value={night} mono disabled={!settings!.quiet_hours} onchange={(value) => setQuiet(true, value)} />
								</span>
								<Toggle label={m.general_quiet()} checked={!!settings!.quiet_hours} onchange={(on) => setQuiet(on)} />
							{/snippet}
						</SettingRow>
					</SettingsGroup>
				{:else}
					<SettingNote text={m.notif_unloaded()} />
				{/if}
			</div>
			<aside class="sticky top-0 hidden w-58 shrink-0 flex-col gap-5 self-start pt-24 xl:flex">
				<PageToc label={m.general_on_page()} links={groups} {active} />
			</aside>
		</div>
	</div>
{/if}
