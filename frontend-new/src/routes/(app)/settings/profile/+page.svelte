<script lang="ts">
	import { ArrowUp, X } from '@lucide/svelte';
	import { invalidate, invalidateAll, settingsPage } from '$lib/settings/popup.svelte';
	import { settingsAction } from '$lib/settings/action';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { clock } from '$lib/clock';
	import { dayKey } from '$lib/chat/dates';
	import { dayMonth, duration, heatmap, statTiles, usernameProblem } from '$lib/settings/profile';
	import { formatTokens } from '$lib/adapters/shell';
	import { phoneView } from '$lib/phone.svelte';
	import { getThemeContext } from '$lib/themeContext';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Switch from '$lib/ui/primitives/Switch.svelte';
	import Face from '$lib/ui/blocks/Face.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import SettingsGroup from '$lib/ui/blocks/SettingsGroup.svelte';
	import SettingsScreen from '$lib/ui/blocks/SettingsScreen.svelte';

	let { data } = $props();

	const PATH = '/settings/profile';
	const SHOWCASE_MAX = 3;
	const language = getLocale();
	const time = clock();
	const guess = () => data.phone;
	const phone = phoneView(guess());
	const themes = getThemeContext();
	const theme = $derived(themes?.theme ?? data.theme);
	const profile = $derived(data.profile);
	const shownName = $derived(profile.display_name || profile.username || profile.email.split('@')[0]);

	let name = $derived(profile.display_name ?? '');
	let username = $derived(profile.username ?? '');
	let showStats = $derived(profile.show_stats_publicly);
	let showCrew = $derived(profile.show_crew_publicly);
	let saving = $state(false);
	let failed = $state<string>();

	let check = $state<{ name: string; available: boolean; reason: string | null }>();
	const wanted = $derived(username.trim().replace(/^@/, ''));
	const link = $derived(`${settingsPage.url.host}/@${wanted}`);
	$effect(() => {
		const typed = wanted;
		if (!typed || typed === profile.username || usernameProblem(typed)) return;
		const wait = setTimeout(async () => {
			const answer = await fetch(`${PATH}/username?name=${encodeURIComponent(typed)}`).then((response) => (response.ok ? response.json() : null)).catch(() => null);
			if (answer) check = { name: typed, ...answer };
		}, 400);
		return () => clearTimeout(wait);
	});
	const usernameError = $derived(failed ?? usernameProblem(wanted) ?? (check?.name === wanted && !check.available ? (check.reason ?? m.profile_username_taken()) : undefined));
	const usernameHelper = $derived(check?.name === wanted && check.available ? m.profile_username_free({ link }) : wanted ? link : m.profile_username_help());
	const changed = $derived(name.trim() !== (profile.display_name ?? '') || wanted !== (profile.username ?? ''));

	type Change = { display_name?: string; username?: string; show_stats_publicly?: boolean; show_crew_publicly?: boolean; showcase?: string[] };
	async function save(change: Change): Promise<boolean> {
		const all = {
			display_name: profile.display_name ?? '',
			username: profile.username ?? '',
			show_stats_publicly: profile.show_stats_publicly,
			show_crew_publicly: profile.show_crew_publicly,
			showcase: profile.showcase_projects.map((one) => one.id),
			...change,
		};
		saving = true;
		const answer = await settingsAction(PATH, 'save', {
			display_name: all.display_name,
			username: all.username,
			show_stats_publicly: String(all.show_stats_publicly),
			show_crew_publicly: String(all.show_crew_publicly),
			showcase: JSON.stringify(all.showcase),
		});
		saving = false;
		if (!answer.ok) {
			if (answer.problem?.field === 'username') failed = answer.problem.message;
			else if (answer.problem) toasts.show({ kind: 'error', title: m.general_save_failed(), detail: answer.problem.message });
			return false;
		}
		await refresh();
		return true;
	}
	const refresh = () => Promise.all([invalidate('app:profile'), invalidate('app:shell')]);

	async function saveDetails() {
		if (saving || !changed || usernameError) return;
		if (await save({ display_name: name, username })) toasts.show({ kind: 'success', title: m.profile_saved() });
	}

	let picker: HTMLInputElement | undefined = $state();
	let uploading = $state(false);
	async function upload(file: File, again = true): Promise<void> {
		uploading = true;
		const response = await fetch('/profile/avatar', { method: 'POST', headers: { 'content-type': file.type || 'application/octet-stream' }, body: file }).catch(() => null);
		if (response?.status === 401 && again) {
			await invalidateAll();
			return upload(file, false);
		}
		uploading = false;
		if (!response?.ok) {
			const said = response ? await response.text().catch(() => '') : '';
			return void toasts.show({ kind: 'error', title: m.profile_photo_failed(), detail: said || undefined });
		}
		toasts.show({ kind: 'success', title: m.profile_photo_saved() });
		await refresh();
	}
	async function removePhoto() {
		const answer = await settingsAction(PATH, 'removePhoto');
		if (answer.ok) return void (await refresh());
		if (answer.problem) toasts.show({ kind: 'error', title: m.profile_photo_failed(), detail: answer.problem.message });
	}

	const showcase = $derived(profile.showcase_projects);
	const addable = $derived(data.live.filter((project) => !showcase.some((one) => one.id === project.id)));
	let adding = $state('');
	const show = (ids: string[]) => save({ showcase: ids });
	function raise(index: number) {
		const ids = showcase.map((one) => one.id);
		[ids[index - 1], ids[index]] = [ids[index], ids[index - 1]];
		void show(ids);
	}

	const today = $derived(dayKey(time.now, data.timeZone ?? 'UTC'));
	const map = $derived(heatmap(profile.activity, today, language, phone.current ? 20 : 40));
	const tiles = $derived(statTiles(profile.stats, profile.joined_at, language).filter((_, index) => index !== 2));
	const dayLine = (one: { date: string; tokens: number }) => `${dayMonth(new Date(`${one.date}T00:00:00Z`), language)} · ${formatTokens(one.tokens)}`;
</script>

<svelte:head><title>{m.settings_profile()} · {m.app_name()}</title></svelte:head>

<SettingsScreen title={m.settings_profile()} phone={phone.current} {theme} back={{ href: '/settings', label: m.settings_nav() }}>
	<form
		class="pf"
		onsubmit={(event) => {
			event.preventDefault();
			void saveDetails();
		}}
	>
		<div class="pf-photo">
			<Face name={shownName} src={profile.avatar_url} size={64} />
			<Button size="sm" loading={uploading} onclick={() => picker?.click()}>{m.profile_change_photo()}</Button>
			{#if profile.avatar_url}<Button size="sm" variant="ghost" onclick={removePhoto}>{m.profile_remove_photo()}</Button>{/if}
			<input
				bind:this={picker}
				type="file"
				accept="image/png,image/jpeg,image/webp,image/gif"
				hidden
				onchange={(event) => {
					const file = event.currentTarget.files?.[0];
					event.currentTarget.value = '';
					if (file) void upload(file);
				}}
			/>
		</div>
		<div class="pf-fields">
			<Input label={m.profile_display_name()} name="display_name" bind:value={name} autocomplete="name" />
			<Input label={m.profile_username()} name="username" bind:value={username} autocomplete="username" helper={usernameHelper} error={usernameError} oninput={() => (failed = undefined)} />
		</div>
		{#if changed}<div><Button size="sm" variant="primary" type="submit" loading={saving} disabled={!!usernameError}>{m.profile_save()}</Button></div>{/if}
	</form>

	<SettingsGroup title={m.profile_activity()}>
		<dl class="pf-stats">
			{#each tiles as tile (tile.label)}<div><dt>{tile.label}</dt><dd>{tile.value}</dd></div>{/each}
		</dl>
		<div class="pf-map" role="img" aria-label={m.profile_activity_total({ total: formatTokens(map.total) })} style:--weeks={map.weeks.length}>
			{#each map.weeks as week, index (index)}
				<span class="pf-week">{#each week as one, at (at)}<i data-level={one?.level} class:pf-none={!one} title={one ? dayLine(one) : undefined}></i>{/each}</span>
			{/each}
		</div>
	</SettingsGroup>

	<SettingsGroup title={m.profile_public()}>
		<SettingRow title={m.profile_show_stats()} hint={m.profile_show_stats_body()}>
			{#snippet control()}<Switch label={m.profile_show_stats()} checked={showStats} onchange={async (on) => ((showStats = on), (await save({ show_stats_publicly: on })) || (showStats = !on))} />{/snippet}
		</SettingRow>
		<SettingRow title={m.profile_show_crew()} hint={m.profile_show_crew_body()}>
			{#snippet control()}<Switch label={m.profile_show_crew()} checked={showCrew} onchange={async (on) => ((showCrew = on), (await save({ show_crew_publicly: on })) || (showCrew = !on))} />{/snippet}
		</SettingRow>
	</SettingsGroup>

	<SettingsGroup title={m.profile_showcase()} note={showcase.length || addable.length ? undefined : m.profile_showcase_none()}>
		{#snippet action()}<span class="pf-count">{m.profile_showcase_count({ count: showcase.length })}</span>{/snippet}
		{#each showcase as project, index (project.id)}
			<SettingRow title={project.name} hint={project.build_duration_secs ? m.profile_built({ time: duration(project.build_duration_secs) }) : undefined}>
				{#snippet control()}
					{#if index > 0}<Button size="sm" variant="ghost" iconOnly ariaLabel="{m.profile_move_up()}: {project.name}" onclick={() => raise(index)}><Icon icon={ArrowUp} size={16} /></Button>{/if}
					<Button size="sm" variant="ghost" iconOnly ariaLabel="{m.profile_remove_feature()}: {project.name}" onclick={() => show(showcase.filter((one) => one.id !== project.id).map((one) => one.id))}><Icon icon={X} size={16} /></Button>
				{/snippet}
			</SettingRow>
		{/each}
		{#if showcase.length < SHOWCASE_MAX && addable.length}
			<div class="pf-add">
				<Select
					options={[{ value: '', label: m.profile_showcase_add() }, ...addable.map((project) => ({ value: project.id, label: project.name }))]}
					bind:value={adding}
					onchange={async (id) => {
						if (id) await show([...showcase.map((one) => one.id), id]);
						adding = '';
					}}
				/>
			</div>
		{/if}
	</SettingsGroup>
</SettingsScreen>

<style>
	.pf {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.pf-photo {
		display: flex;
		align-items: center;
		gap: 12px;
	}

	.pf-fields {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
		align-items: start;
		gap: 16px;
	}

	.pf-stats {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(130px, 1fr));
		gap: 16px;
		margin: 0;
		padding: 16px 0;
	}

	dt {
		font-size: 12.5px;
		color: var(--nv-text-3);
	}

	dd {
		margin: 2px 0 0;
		font-size: var(--nv-text-lg);
		font-weight: var(--nv-weight-medium);
		font-variant-numeric: tabular-nums;
	}

	.pf-map {
		display: grid;
		grid-template-columns: repeat(var(--weeks), minmax(0, 1fr));
		gap: 3px;
	}

	.pf-week {
		display: grid;
		gap: 3px;
	}

	.pf-map i {
		aspect-ratio: 1;
		border-radius: 3px;
		background: var(--nv-surface-hover);
	}

	.pf-map i[data-level='1'] {
		background: color-mix(in oklab, var(--nv-accent) 30%, var(--nv-surface));
	}

	.pf-map i[data-level='2'] {
		background: color-mix(in oklab, var(--nv-accent) 50%, var(--nv-surface));
	}

	.pf-map i[data-level='3'] {
		background: color-mix(in oklab, var(--nv-accent) 75%, var(--nv-surface));
	}

	.pf-map i[data-level='4'] {
		background: var(--nv-accent);
	}

	.pf-map .pf-none {
		background: transparent;
	}

	.pf-count {
		font-size: 12.5px;
		color: var(--nv-text-3);
	}

	.pf-add {
		max-width: 260px;
		padding: 12px 0;
	}
</style>
