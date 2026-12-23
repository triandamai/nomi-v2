<script lang="ts">
	import type { Component } from 'svelte';
	import { Calendar, ChartColumn, FileText, Globe, Lightbulb, MessageCircle, PenLine, Pencil, Receipt, Search, ShieldCheck, Sparkles, Table, type LucideProps } from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { invalidate, settingsPage } from '$lib/settings/popup.svelte';
	import { settingsAction } from '$lib/settings/action';
	import { isLink, skillSummary, skillTitle, type LibrarySkill, type OwnSkill } from '$lib/settings/skills';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { phoneView } from '$lib/phone.svelte';
	import { getThemeContext } from '$lib/themeContext';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Prose from '$lib/ui/primitives/Prose.svelte';
	import Switch from '$lib/ui/primitives/Switch.svelte';
	import ConfirmDialog from '$lib/ui/blocks/ConfirmDialog.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import SettingsGroup from '$lib/ui/blocks/SettingsGroup.svelte';
	import SettingsScreen from '$lib/ui/blocks/SettingsScreen.svelte';

	let { data } = $props();

	const PATH = '/settings/skills';
	const ICONS: Record<string, Component<LucideProps>> = {
		invoice: Receipt,
		file: FileText,
		chat: MessageCircle,
		tag: Pencil,
		pen: PenLine,
		notes: FileText,
		chart: ChartColumn,
		table: Table,
		shield: ShieldCheck,
		search: Search,
		globe: Globe,
		calendar: Calendar,
	};
	const language = getLocale();
	const guess = () => data.phone;
	const phone = phoneView(guess());
	const themes = getThemeContext();
	const theme = $derived(themes?.theme ?? data.theme);

	const params = $derived(settingsPage.url.searchParams);
	const mine = $derived(data.mine.find((one) => one.id === params.get('skill')));
	const ready = $derived(data.library.find((one) => one.slug === params.get('ready')));
	const toAdd = $derived(data.library.filter((one) => !one.added));
	const title = (skill: OwnSkill) => skillTitle(skill, data.library, language);
	const iconOf = (skill: OwnSkill) => ICONS[data.library.find((one) => skill.origin === 'library' && one.slug === skill.name)?.icon ?? ''] ?? (skill.origin === 'nomi' ? Sparkles : Lightbulb);

	let wanted = $state('');
	let busy = $state('');
	let failed = $state<string>();
	let removing = $state<OwnSkill | null>(null);
	let switched = $state<Record<string, boolean>>({});
	const link = $derived(isLink(wanted));
	const on = (skill: OwnSkill) => switched[skill.id] ?? skill.enabled;

	async function make() {
		failed = undefined;
		const text = wanted.trim();
		if (!link) return void goto(`/chat/new?q=${encodeURIComponent(text ? m.skill_ask_about({ text }) : m.skill_ask())}`);
		busy = 'import';
		const answer = await settingsAction(PATH, 'import', { url: text });
		busy = '';
		if (!answer.ok) return void (failed = answer.problem?.message);
		wanted = '';
		toasts.show({ kind: 'success', title: m.skill_added() });
		await invalidate('app:skills');
	}

	async function add(skill: LibrarySkill) {
		busy = skill.slug;
		const answer = await settingsAction(PATH, 'add', { slug: skill.slug });
		busy = '';
		if (!answer.ok) return void toasts.show({ kind: 'error', title: answer.problem?.message ?? m.action_failed() });
		if (ready) await goto(PATH, { noScroll: true });
		await invalidate('app:skills');
	}

	async function flip(skill: OwnSkill, next: boolean) {
		switched[skill.id] = next;
		const answer = await settingsAction(PATH, 'switch', { id: skill.id, on: String(next) });
		if (!answer.ok) toasts.show({ kind: 'error', title: answer.problem?.message ?? m.action_failed() });
		await invalidate('app:skills');
		delete switched[skill.id];
	}

	async function remove() {
		if (!removing) return;
		busy = 'remove';
		const answer = await settingsAction(PATH, 'remove', { id: removing.id });
		busy = '';
		if (!answer.ok) return void (failed = answer.problem?.message);
		removing = null;
		await goto(PATH, { noScroll: true });
		await invalidate('app:skills');
	}
</script>

<svelte:head><title>{m.skill_title()} · {m.app_name()}</title></svelte:head>

{#snippet mark(icon: Component<LucideProps>)}<span class="sk-mark"><Icon {icon} size={18} /></span>{/snippet}

{#if mine || ready}
	<SettingsScreen title={mine ? title(mine) : ready ? ready.title[language] : ''} phone={phone.current} {theme} nested back={{ href: PATH, label: m.skill_title() }}>
		{#snippet actions()}
			{#if mine}<Switch label={m.skill_use({ name: title(mine) })} checked={on(mine)} onchange={(next) => void flip(mine, next)} />{:else if ready}<Button size="sm" variant="primary" loading={busy === ready.slug} disabled={ready.added} onclick={() => void add(ready)}>{ready.added ? m.skill_added_already() : m.skill_add()}</Button>{/if}
		{/snippet}
		<p class="sk-about">{mine ? skillSummary(mine, data.library, language) : ready?.summary[language]}</p>
		{#if data.opened}<div class="sk-text"><Prose html={data.opened.html} size="article" /></div>{/if}
		{#if mine}
			<div class="sk-foot">
				{#if mine.source_url}<a href={mine.source_url} target="_blank" rel="noreferrer">{m.skill_from_github()}</a>{/if}
				<Button size="sm" variant="ghost" onclick={() => ((failed = undefined), (removing = mine))}>{m.skill_remove()}</Button>
			</div>
		{/if}
	</SettingsScreen>
{:else}
	<SettingsScreen title={m.skill_title()} phone={phone.current} {theme} back={{ href: '/settings', label: m.settings_nav() }}>
		<form
			class="sk-new"
			data-no-draft
			onsubmit={(event) => {
				event.preventDefault();
				if (!busy) void make();
			}}
		>
			<Input label={m.skill_new()} placeholder={m.skill_new_hint()} autocomplete="off" maxlength={500} enterkeyhint="go" bind:value={wanted} error={failed} oninput={() => (failed = undefined)} />
			<Button variant="primary" type="submit" loading={busy === 'import'}>{link ? m.skill_from_link() : m.skill_with_nomi()}</Button>
		</form>

		{#if data.mine.length}
			<SettingsGroup title={m.skill_yours()} note={m.skill_yours_note()}>
				{#each data.mine as skill (skill.id)}
					<div class="sk-row">
						<SettingRow title={title(skill)} hint={skillSummary(skill, data.library, language)} href="{PATH}?skill={skill.id}">
							{#snippet media()}{@render mark(iconOf(skill))}{/snippet}
						</SettingRow>
						<Switch label={m.skill_use({ name: title(skill) })} checked={on(skill)} onchange={(next) => void flip(skill, next)} />
					</div>
				{/each}
			</SettingsGroup>
		{/if}

		{#if toAdd.length}
			<SettingsGroup title={m.skill_ready()}>
				{#each toAdd as skill (skill.slug)}
					<div class="sk-row">
						<SettingRow title={skill.title[language]} hint={skill.summary[language]} href="{PATH}?ready={skill.slug}">
							{#snippet media()}{@render mark(ICONS[skill.icon] ?? Lightbulb)}{/snippet}
						</SettingRow>
						<Button size="sm" loading={busy === skill.slug} ariaLabel={m.skill_add_named({ name: skill.title[language] })} onclick={() => void add(skill)}>{m.skill_add()}</Button>
					</div>
				{/each}
			</SettingsGroup>
		{/if}
	</SettingsScreen>
{/if}

<ConfirmDialog open={removing !== null} title={m.skill_remove_title({ name: removing ? title(removing) : '' })} body={m.skill_remove_body()} confirm={m.skill_remove()} danger busy={busy === 'remove'} error={failed} onconfirm={remove} onclose={() => (removing = null)} />

<style>
	.sk-new {
		display: flex;
		align-items: flex-end;
		gap: 8px;
	}

	.sk-new > :global(:first-child) {
		min-width: 0;
		flex: 1;
	}

	.sk-new:has(:global([role='alert'])) {
		align-items: center;
	}

	.sk-mark {
		display: inline-flex;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-sm);
		color: var(--nv-text-2);
	}

	.sk-row {
		display: flex;
		align-items: center;
		gap: 8px;
		border-bottom: 1px solid var(--nv-border);
	}

	.sk-row:last-child {
		border-bottom: 0;
	}

	.sk-row > :global(:first-child) {
		border-bottom: 0;
		min-width: 0;
		flex: 1;
	}

	.sk-about {
		margin: 0;
		font-size: var(--nv-text-md);
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.sk-text {
		padding: 16px 20px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-md);
	}

	.sk-foot {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		font-size: 13px;
	}

	.sk-foot a {
		color: var(--nv-text-2);
	}

	@media (max-width: 767px) {
		.sk-new {
			flex-direction: column;
			align-items: stretch;
		}
	}
</style>
