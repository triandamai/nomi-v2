<script lang="ts">
	import { invalidate } from '$lib/settings/popup.svelte';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { agentTypeOf } from '$lib/adapters/shell';
	import { mentionOptions } from '$lib/adapters/chat';
	import { phoneView } from '$lib/phone.svelte';
	import { zoneOptions } from '$lib/settings/general';
	import { getThemeContext } from '$lib/themeContext';
	import type { Theme } from '$lib/theme';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Switch from '$lib/ui/primitives/Switch.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import SettingsGroup from '$lib/ui/blocks/SettingsGroup.svelte';
	import SettingsScreen from '$lib/ui/blocks/SettingsScreen.svelte';

	let { data } = $props();

	const guess = () => data.phone;
	const phone = phoneView(guess());
	const themes = getThemeContext();
	const theme = $derived<Theme>(themes?.theme ?? data.theme);
	const language = getLocale();
	const loadedAt = () => new Date(data.now);
	const known = zoneOptions(loadedAt());

	const THEMES: { value: Theme; label: string }[] = [
		{ value: 'system', label: m.theme_system() },
		{ value: 'light', label: m.theme_light() },
		{ value: 'dark', label: m.theme_dark() },
	];

	type Change = { language?: string; timezone?: string; default_agent?: string; enter_sends?: boolean };
	async function save(change: Change): Promise<boolean> {
		const response = await fetch('/preferences', { method: 'PUT', headers: { 'content-type': 'application/json' }, body: JSON.stringify(change) }).catch(() => null);
		const ok = !!response?.ok && !response.redirected;
		if (!ok) toasts.show({ kind: 'error', title: m.general_save_failed() });
		return ok;
	}
	const refresh = () => Promise.all([invalidate('app:preferences'), invalidate('app:shell')]);

	async function changeLanguage(next: string) {
		if (next !== language && (await save({ language: next }))) location.reload();
	}

	const savedZone = $derived(data.preferences.has_stored_timezone ? data.preferences.timezone : '');
	let zone = $derived(savedZone);
	const zones = $derived([
		...(savedZone ? [] : [{ value: '', label: m.general_zone_choose() }]),
		...(zone && !known.some((one) => one.value === zone) ? [{ value: zone, label: zone }] : []),
		...known,
	]);
	async function changeZone(next: string) {
		if (!next) return;
		if (await save({ timezone: next })) await refresh();
		else zone = savedZone;
	}

	const starters = $derived([
		{ value: '', label: 'Nomi' },
		...mentionOptions(data.crew.rows.filter((row) => row.agent)).flatMap((option) => {
			const type = option.kind === 'crew' && option.agent !== 'nomi' ? agentTypeOf(option.agent) : undefined;
			return type ? [{ value: type, label: option.name }] : [];
		}),
	]);
	const savedStarter = $derived(starters.some((one) => one.value === data.preferences.default_agent) ? (data.preferences.default_agent ?? '') : '');
	let starter = $derived(savedStarter);
	async function changeStarter(next: string) {
		if (await save({ default_agent: next })) await refresh();
		else starter = savedStarter;
	}

	let enterSends = $derived(data.preferences.enter_sends ?? true);
	async function changeEnter(on: boolean) {
		enterSends = on;
		if (await save({ enter_sends: on })) await refresh();
		else enterSends = !on;
	}
</script>

<svelte:head><title>{m.settings_preferences()} · {m.app_name()}</title></svelte:head>

<SettingsScreen title={m.settings_preferences()} phone={phone.current} {theme} back={{ href: '/settings', label: m.settings_nav() }}>
	<section class="pr-look" aria-labelledby="pr-theme">
		<h2 id="pr-theme">{m.general_appearance()}</h2>
		<div class="pr-themes" role="radiogroup" aria-labelledby="pr-theme">
			{#each THEMES as option (option.value)}
				<label class="pr-theme">
					<input type="radio" name="theme" value={option.value} checked={theme === option.value} onchange={() => void themes?.changeTheme(option.value)} />
					<span class="pr-art" data-look={option.value} aria-hidden="true">
						{#each option.value === 'system' ? ['light', 'dark'] : [option.value] as look (look)}
							<span class="pr-mini" data-nv-root data-theme={look}><i class="pr-rail"></i><i class="pr-page"><b></b><b></b><em></em></i></span>
						{/each}
					</span>
					<span class="pr-name">{option.label}</span>
				</label>
			{/each}
		</div>
	</section>

	<SettingsGroup title={m.general_language_region()}>
		<SettingRow title={m.general_language()}>
			{#snippet control()}
				<Segmented ariaLabel={m.general_language()} options={[{ value: 'en', label: m.language_en() }, { value: 'id', label: m.language_id() }]} value={language} onchange={changeLanguage} />
			{/snippet}
		</SettingRow>
		<SettingRow title={m.general_zone()} hint={savedZone ? undefined : m.general_zone_unset()}>
			{#snippet control()}<span class="pr-pick"><Select ariaLabel={m.general_zone()} options={zones} bind:value={zone} onchange={changeZone} /></span>{/snippet}
		</SettingRow>
	</SettingsGroup>

	<SettingsGroup title={m.general_chat()}>
		<SettingRow title={m.general_starts_with()} hint={m.general_starts_with_body()}>
			{#snippet control()}<span class="pr-pick pr-short"><Select ariaLabel={m.general_starts_with()} options={starters} bind:value={starter} onchange={changeStarter} /></span>{/snippet}
		</SettingRow>
		<SettingRow title={m.general_enter_sends()} hint={enterSends ? m.general_enter_sends_on() : m.general_enter_sends_off()}>
			{#snippet control()}<Switch label={m.general_enter_sends()} checked={enterSends} onchange={changeEnter} />{/snippet}
		</SettingRow>
	</SettingsGroup>
</SettingsScreen>

<style>
	.pr-look {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	h2 {
		margin: 0;
		font-size: var(--nv-text-md);
		font-weight: var(--nv-weight-medium);
		color: var(--nv-text-3);
	}

	.pr-themes {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 12px;
	}

	.pr-theme {
		position: relative;
		display: flex;
		flex-direction: column;
		gap: 8px;
		font-size: 13px;
		color: var(--nv-text-2);
		cursor: pointer;
	}

	.pr-theme input {
		position: absolute;
		opacity: 0;
	}

	.pr-art {
		display: flex;
		overflow: hidden;
		aspect-ratio: 16 / 9;
		border-radius: var(--nv-r-md);
		outline: 1px solid var(--nv-border-strong);
	}

	.pr-theme:has(input:checked) {
		color: var(--nv-text);
	}

	.pr-theme:has(input:checked) .pr-art {
		outline: 2px solid var(--nv-accent);
	}

	.pr-theme:has(input:focus-visible) .pr-art {
		outline: 2px solid var(--nv-accent);
		outline-offset: 2px;
	}

	.pr-mini {
		display: flex;
		min-width: 0;
		flex: 1;
	}

	.pr-rail {
		width: 22%;
		background: var(--nv-rail);
		border-inline-end: 1px solid var(--nv-border);
	}

	.pr-page {
		display: flex;
		flex: 1;
		flex-direction: column;
		justify-content: flex-end;
		gap: 5px;
		padding: 10%;
	}

	.pr-page b {
		width: 70%;
		height: 4px;
		border-radius: 2px;
		background: var(--nv-surface-hover);
	}

	.pr-page b + b {
		width: 45%;
	}

	.pr-page em {
		height: 12px;
		border: 1px solid var(--nv-border-strong);
		border-radius: 4px;
		background: var(--nv-surface);
	}

	.pr-name {
		text-align: center;
	}

	.pr-pick {
		width: 220px;
	}

	.pr-short {
		width: 140px;
	}
</style>
