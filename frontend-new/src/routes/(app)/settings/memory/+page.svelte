<script lang="ts">
	import { Pencil, Trash2 } from '@lucide/svelte';
	import { invalidate } from '$lib/settings/popup.svelte';
	import { settingsAction } from '$lib/settings/action';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { crewOf } from '$lib/adapters/shell';
	import { CREW } from '$lib/ds/agents/crew';
	import type { MemoryItem } from '$lib/adapters/api';
	import type { MemorySettingsChange, MemorySettingsValues } from '$lib/ds/settings/MemorySettings.svelte';
	import { phoneView } from '$lib/phone.svelte';
	import { getThemeContext } from '$lib/themeContext';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Switch from '$lib/ui/primitives/Switch.svelte';
	import Textarea from '$lib/ui/primitives/Textarea.svelte';
	import ConfirmDialog from '$lib/ui/blocks/ConfirmDialog.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import SettingsGroup from '$lib/ui/blocks/SettingsGroup.svelte';
	import SettingsScreen from '$lib/ui/blocks/SettingsScreen.svelte';
	import DesignTasteSection from './DesignTasteSection.svelte';

	let { data } = $props();

	const PATH = '/settings/memory';
	const SHORT = 8;
	const UNDO_MS = 6_000;
	const language = getLocale();
	const guess = () => data.phone;
	const phone = phoneView(guess());
	const themes = getThemeContext();
	const theme = $derived(themes?.theme ?? data.theme);
	const KINDS: Record<string, () => string> = { preference: m.memory_kind_preference, person: m.memory_kind_person, routine: m.memory_kind_routine, goal: m.memory_kind_goal, fact: m.memory_kind_fact };

	let query = $state('');
	let all = $state(false);
	let gone = $state<string[]>([]);
	const kept = $derived(data.memories.filter((memory) => !gone.includes(memory.id)));
	const found = $derived(
		kept
			.filter((memory) => memory.content.toLowerCase().includes(query.trim().toLowerCase()))
			.toSorted((a, b) => Number(b.needs_check) - Number(a.needs_check) || b.updated_at.localeCompare(a.updated_at)),
	);
	const listed = $derived(all || query ? found : found.slice(0, SHORT));

	function learner(type: string | null | undefined): string | undefined {
		if (!type) return undefined;
		const agent = crewOf(type);
		return CREW.find((one) => one.id === agent)?.name ?? type.charAt(0).toUpperCase() + type.slice(1).replaceAll('_', ' ');
	}
	function about(memory: MemoryItem): string {
		if (memory.needs_check) return m.memory_check();
		const by = learner(memory.learned_by);
		return [(KINDS[memory.kind] ?? (() => memory.kind))(), by && m.memory_learned_by({ name: by })].filter(Boolean).join(' · ');
	}

	let editing = $state<MemoryItem | null>(null);
	let draft = $state('');
	let busy = $state(false);
	let failed = $state<string>();
	function edit(memory: MemoryItem) {
		draft = memory.content;
		failed = undefined;
		editing = memory;
	}
	async function saveEdit() {
		if (!editing) return;
		busy = true;
		const answer = await settingsAction(PATH, 'edit', { id: editing.id, content: draft.trim() });
		busy = false;
		if (!answer.ok) return void (failed = answer.problem?.message);
		editing = null;
		await invalidate('app:memory');
	}

	async function confirm(memory: MemoryItem) {
		const answer = await settingsAction(PATH, 'confirm', { id: memory.id });
		if (!answer.ok && answer.problem) toasts.show({ kind: 'error', title: answer.problem.message });
		await invalidate('app:memory');
	}

	function forget(memory: MemoryItem) {
		gone = [...gone, memory.id];
		const back = () => (gone = gone.filter((id) => id !== memory.id));
		const send = setTimeout(async () => {
			const answer = await settingsAction(PATH, 'forget', { id: memory.id });
			if (!answer.ok && answer.problem) toasts.show({ kind: 'error', title: answer.problem.message });
			await invalidate('app:memory');
			back();
		}, UNDO_MS);
		toasts.show({
			kind: 'success',
			title: m.memory_forgotten(),
			duration: UNDO_MS,
			action: {
				label: m.memory_undo(),
				onclick: () => {
					clearTimeout(send);
					back();
				},
			},
		});
	}

	async function forgetTaste(id: string): Promise<boolean> {
		const answer = await settingsAction(PATH, 'forgetTaste', { id });
		if (!answer.ok) {
			if (answer.problem) toasts.show({ kind: 'error', title: answer.problem.message });
			return false;
		}
		await invalidate('app:memory');
		return true;
	}

	const savedProfile = $derived(data.profile?.text ?? '');
	let profile = $derived(savedProfile);
	let profileBusy = $state(false);
	let profileError = $state<string>();
	async function saveProfile() {
		profileBusy = true;
		const answer = await settingsAction(PATH, 'profile', { text: profile.trim() });
		profileBusy = false;
		profileError = answer.ok ? undefined : answer.problem?.message;
		if (!answer.ok) return;
		toasts.show({ kind: 'success', title: m.memory_profile_saved() });
		await invalidate('app:memory');
	}

	let settings = $derived<MemorySettingsValues | null>(data.settings);
	async function change(next: MemorySettingsChange) {
		if (!settings) return;
		const before = settings;
		settings = { ...settings, ...next };
		const answer = await settingsAction(PATH, 'settings', Object.fromEntries(Object.entries(next).map(([key, value]) => [key, String(value)])));
		if (answer.ok) return void (settings = answer.data.settings as MemorySettingsValues);
		settings = before;
		toasts.show({ kind: 'error', title: m.memory_settings_saved_failed(), detail: answer.problem?.message });
	}
	const SWITCHES = [
		{ key: 'learn_from_chats', title: m.memory_learn(), hint: m.memory_learn_body() },
		{ key: 'keep_profile', title: m.memory_keep_profile(), hint: m.memory_keep_profile_body() },
		{ key: 'search_past_chats', title: m.memory_search_chats(), hint: m.memory_search_chats_body() },
	] as const;
	const LIMITS = [
		{ key: 'memory_budget', used: 'memory_used', title: m.memory_budget_memory(), steps: [1_000, 2_000, 5_000, 10_000, 20_000, 50_000, 100_000] },
		{ key: 'profile_budget', used: 'profile_used', title: m.memory_budget_profile(), steps: [250, 500, 1_000, 2_000, 4_000] },
	] as const;
	const number = (value: number) => value.toLocaleString(language === 'id' ? 'id-ID' : 'en-US');
	const steps = (own: number, usual: readonly number[]) => [...new Set([...usual, own])].sort((a, b) => a - b).map((value) => ({ value: String(value), label: m.memory_tokens({ count: number(value) }) }));
</script>

<svelte:head><title>{m.settings_memory_short()} · {m.app_name()}</title></svelte:head>

<SettingsScreen title={m.settings_memory_short()} phone={phone.current} {theme} back={{ href: '/settings', label: m.settings_nav() }}>
	{#snippet actions()}{#if data.memories.length}<Button size="sm" variant="ghost" href={data.exportLink.href} download>{m.phone_memory_export()}</Button>{/if}{/snippet}

	{#if data.profile}
		<form
			class="me-you"
			onsubmit={(event) => {
				event.preventDefault();
				void saveProfile();
			}}
		>
			<Textarea label={m.memory_profile()} rows={4} placeholder={settings && !settings.keep_profile ? m.memory_profile_off() : m.memory_profile_empty()} bind:value={profile} error={profileError} />
			{#if profile.trim() !== savedProfile}<div><Button size="sm" variant="primary" type="submit" loading={profileBusy}>{m.memory_save()}</Button></div>{/if}
		</form>
	{/if}

	<SettingsGroup title={m.memory_remembers()}>
		{#if kept.length > SHORT}<div class="me-search" data-no-draft><Input type="search" placeholder={m.memory_search()} bind:value={query} /></div>{/if}
		{#each listed as memory (memory.id)}
			<SettingRow title={memory.content} hint={about(memory)}>
				{#snippet control()}
					{#if memory.needs_check}<Button size="sm" onclick={() => confirm(memory)}>{m.memory_still_right()}</Button>{/if}
					<Button size="sm" variant="ghost" iconOnly ariaLabel="{m.memory_edit()}: {memory.content}" onclick={() => edit(memory)}><Icon icon={Pencil} size={16} /></Button>
					<Button size="sm" variant="ghost" iconOnly ariaLabel="{m.memory_forget()}: {memory.content}" onclick={() => forget(memory)}><Icon icon={Trash2} size={16} /></Button>
				{/snippet}
			</SettingRow>
		{:else}
			{#if kept.length}
				<p class="me-none">{m.memory_none_match()}</p>
			{:else}
				<div class="me-empty"><Mascot agent="nomi" size={96} live /><p>{m.memory_none_body()}</p></div>
			{/if}
		{/each}
		{#if found.length > listed.length}<button type="button" class="me-more" onclick={() => (all = true)}>{m.memory_show_all({ count: found.length })}</button>{/if}
	</SettingsGroup>

	<DesignTasteSection lessons={data.designTaste} {theme} onforget={forgetTaste} onretry={() => void invalidate('app:memory')} />

	{#if settings}
		{@const values = settings}
		<SettingsGroup title={m.memory_learning()}>
			{#each SWITCHES as one (one.key)}
				<SettingRow title={one.title} hint={one.hint}>
					{#snippet control()}<Switch label={one.title} checked={values[one.key]} onchange={(on) => void change({ [one.key]: on })} />{/snippet}
				</SettingRow>
			{/each}
			{#each LIMITS as one (one.key)}
				<SettingRow title={one.title} hint={m.memory_limit_used({ used: number(values[one.used]) })}>
					{#snippet control()}<span class="me-limit"><Select ariaLabel={one.title} options={steps(values[one.key], one.steps)} value={String(values[one.key])} onchange={(value) => void change({ [one.key]: Number(value) })} /></span>{/snippet}
				</SettingRow>
			{/each}
		</SettingsGroup>
	{/if}
</SettingsScreen>

<ConfirmDialog open={editing !== null} title={m.memory_edit()} confirm={m.memory_save()} {busy} disabled={!draft.trim() || draft.trim() === editing?.content} onconfirm={saveEdit} onclose={() => (editing = null)}>
	<Textarea label={m.memory_field()} rows={4} bind:value={draft} error={failed} />
</ConfirmDialog>

<style>
	.me-you {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.me-search {
		padding: 12px 0;
	}

	p {
		margin: 0;
		font-size: 13px;
		line-height: 1.5;
		color: var(--nv-text-3);
	}

	.me-none {
		padding: 16px 0;
	}

	.me-empty {
		display: flex;
		align-items: center;
		flex-direction: column;
		gap: 12px;
		padding: 28px 0;
		text-align: center;
	}

	.me-more {
		min-height: 44px;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		font: inherit;
		font-size: 13px;
		text-align: start;
		cursor: pointer;
	}

	.me-more:hover {
		color: var(--nv-text);
	}

	.me-limit {
		width: 160px;
	}
</style>
