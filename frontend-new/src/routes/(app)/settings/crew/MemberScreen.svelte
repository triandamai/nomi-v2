<script lang="ts">
	import { invalidate as invalidateApp, goto } from '$app/navigation';
	import { invalidate } from '$lib/settings/popup.svelte';
	import { settingsAction } from '$lib/settings/action';
	import { alwaysOn, takesTasks, type OpenMember } from '$lib/settings/crew';
	import { plainName } from '$lib/settings/skills';
	import { m } from '$lib/paraglide/messages';
	import { crewOf } from '$lib/adapters/shell';
	import type { CrewMember } from '$lib/adapters/api';
	import type { Snippet } from 'svelte';
	import { AGENT_SHAPES, AGENT_TONES, isAgentShape, isAgentTone, type AgentShapeName, type AgentTone } from '$lib/ds/agents/shapes';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Switch from '$lib/ui/primitives/Switch.svelte';
	import Textarea from '$lib/ui/primitives/Textarea.svelte';
	import ConfirmDialog from '$lib/ui/blocks/ConfirmDialog.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import SettingsGroup from '$lib/ui/blocks/SettingsGroup.svelte';
	import SettingsScreen from '$lib/ui/blocks/SettingsScreen.svelte';

	type Props = {
		member: CrewMember;
		opened: OpenMember | null;
		phone: boolean;
		theme: 'dark' | 'light' | 'system';
		status: string;
		model: Snippet;
		extra?: Snippet;
		face: Snippet<[CrewMember, 32 | 96]>;
	};

	let { member, opened, phone, theme, status, model, extra, face }: Props = $props();

	const PATH = '/settings/crew';
	const name = $derived(member.name);
	const type = $derived(member.agent_type);
	const agent = $derived(member.is_dynamic ? undefined : crewOf(type));
	const chat = $derived(agent ? (agent === 'nomi' ? '/chat/new' : `/chat/new?crew=${agent}`) : `/chat/new?agent=${encodeURIComponent(name)}`);
	const uses = $derived(opened?.type === type ? opened.uses : null);
	const works = $derived(takesTasks(type));

	let enabled = $derived(member.enabled ?? true);
	let memory = $derived<string>(uses?.memory ?? 'all');
	let flipped = $state<Record<string, boolean>>({});

	let editing = $state<'look' | 'how' | 'remove' | null>(null);
	let busy = $state(false);
	let failed = $state<string>();
	let draft = $state<{ name: string; role: string; shape: AgentShapeName; tone: AgentTone }>({ name: '', role: '', shape: 'clover4', tone: 'glow' });
	let how = $state('');

	const refused = (message?: string) => toasts.show({ kind: 'error', title: message ?? m.action_failed() });

	async function change(fields: Record<string, string>) {
		const answer = await settingsAction(PATH, 'change', { type, ...fields });
		if (!answer.ok) refused(answer.problem?.message);
		await invalidate('app:crew');
	}

	async function flip(kind: 'app' | 'skill', key: string, on: boolean) {
		flipped[key] = on;
		const answer = await settingsAction(PATH, 'use', { type, kind, key, on: String(on) });
		if (!answer.ok) refused(answer.problem?.message);
		await invalidate('app:crew');
		delete flipped[key];
	}

	function edit(what: 'look' | 'how') {
		failed = undefined;
		if (what === 'how') how = opened?.how ?? '';
		else draft = { name, role: member.role, shape: isAgentShape(member.shape) ? member.shape : 'clover4', tone: isAgentTone(member.tone) ? member.tone : 'glow' };
		editing = what;
	}

	async function save(action: string, fields: Record<string, string>) {
		busy = true;
		failed = undefined;
		const answer = await settingsAction(PATH, action, { type, ...fields });
		busy = false;
		if (!answer.ok) return void (failed = answer.problem?.message);
		editing = null;
		if (action === 'remove') await goto(PATH, { noScroll: true });
		await invalidate('app:crew');
		if (action !== 'how') await invalidateApp('app:shell');
	}
</script>

<SettingsScreen title={name} {phone} {theme} nested back={{ href: PATH, label: m.settings_crew() }}>
	{#snippet actions()}{#if member.is_own}<Button size="sm" variant="ghost" onclick={() => edit('look')}>{m.member_edit()}</Button>{/if}{/snippet}

	<div class="ms-who">
		{@render face(member, 96)}
		<div class="ms-words"><p>{member.role}</p><p class="ms-quiet">{status}</p></div>
		{#if works}<Button href={chat}>{m.member_message()}</Button>{/if}
	</div>

	<SettingsGroup>
		{#if !alwaysOn(type)}
			<SettingRow title={m.member_on()} hint={m.member_on_hint({ name })}>
				{#snippet control()}<Switch label={m.member_on()} bind:checked={enabled} onchange={(on) => void change({ enabled: String(on) })} />{/snippet}
			</SettingRow>
		{/if}
		{@render model()}
		{#if works && uses}
			<SettingRow title={m.crew_how_works({ name })} hint={opened?.how.split('\n').find((line) => line.trim()) ?? m.member_how_hint()} onclick={() => edit('how')} />
			<SettingRow
				title={m.member_memory()}
				hint={uses.learned === 0 ? m.member_memory_learned_none({ name }) : uses.learned === 1 ? m.member_memory_learned_one({ name }) : m.member_memory_learned({ name, count: uses.learned })}
			>
				{#snippet control()}
					<span class="ms-pick"><Select ariaLabel={m.member_memory()} options={[{ value: 'all', label: m.member_memory_all() }, { value: 'own', label: m.member_memory_own({ name }) }, { value: 'none', label: m.member_memory_none() }]} bind:value={memory} onchange={(reach) => void change({ memory: reach })} /></span>
				{/snippet}
			</SettingRow>
			{#if opened?.routines}<SettingRow title={m.member_routines()} hint={opened.routines === 1 ? m.member_routines_one() : m.member_routines_count({ count: opened.routines })} href="/schedule" />{/if}
		{/if}
	</SettingsGroup>

	{@render extra?.()}

	{#if works && uses}
		<SettingsGroup title={m.skill_title()}>
			{#each uses.skills as skill (skill.id)}
				<SettingRow title={plainName(skill.name)}>
					{#snippet control()}<Switch label={m.skill_use({ name: plainName(skill.name) })} checked={flipped[skill.id] ?? skill.on} onchange={(on) => void flip('skill', skill.id, on)} />{/snippet}
				</SettingRow>
			{:else}
				<SettingRow title={m.member_skills_none()} hint={m.member_skills_none_hint({ name })} href="/settings/skills" />
			{/each}
		</SettingsGroup>
		<SettingsGroup title={m.member_apps()}>
			{#each uses.apps as app (app.app)}
				<SettingRow title={app.name}>
					{#snippet control()}<Switch label={m.skill_use({ name: app.name })} checked={flipped[app.app] ?? app.on} onchange={(on) => void flip('app', app.app, on)} />{/snippet}
				</SettingRow>
			{:else}
				<SettingRow title={m.member_apps_none()} hint={m.member_apps_none_hint({ name })} href="/settings/connections" />
			{/each}
		</SettingsGroup>
	{/if}

	{#if member.is_own}<div><Button size="sm" variant="ghost" onclick={() => ((failed = undefined), (editing = 'remove'))}>{m.member_remove()}</Button></div>{/if}
</SettingsScreen>

<Dialog open={editing === 'how'} title={m.crew_how_works({ name })} subtitle={m.member_how_hint()} onclose={() => (editing = null)}>
	<form
		id="how-form"
		onsubmit={(event) => {
			event.preventDefault();
			void save('how', { text: how });
		}}
	>
		<Textarea rows={12} placeholder={m.member_how_placeholder()} bind:value={how} error={failed} />
	</form>
	{#snippet footer()}
		<Button onclick={() => (editing = null)}>{m.action_cancel()}</Button>
		<Button variant="primary" type="submit" form="how-form" loading={busy} disabled={how.trim() === (opened?.how ?? '').trim()}>{m.memory_save()}</Button>
	{/snippet}
</Dialog>

<Dialog open={editing === 'look'} title={m.member_edit_title({ name })} size="sm" onclose={() => (editing = null)}>
	<form
		id="look-form"
		class="ms-form"
		onsubmit={(event) => {
			event.preventDefault();
			void save('change', draft);
		}}
	>
		<span class="ms-preview"><Mascot agent="nomi" shape={draft.shape} tone={draft.tone} size={96} live /></span>
		<Input label={m.member_name()} maxlength={40} bind:value={draft.name} error={failed} />
		<Input label={m.member_job()} maxlength={200} bind:value={draft.role} />
		<div class="ms-looks" role="radiogroup" aria-label={m.member_look()}>
			{#each AGENT_SHAPES as shape, index (shape)}
				<button type="button" role="radio" aria-checked={draft.shape === shape} aria-label="{m.member_look()} {index + 1}" onclick={() => (draft.shape = shape)}><Mascot agent="nomi" {shape} tone={draft.tone} size={32} live={false} /></button>
			{/each}
		</div>
		<div class="ms-looks" role="radiogroup" aria-label={m.member_color()}>
			{#each AGENT_TONES as tone, index (tone)}
				<button type="button" role="radio" aria-checked={draft.tone === tone} aria-label="{m.member_color()} {index + 1}" onclick={() => (draft.tone = tone)}><Mascot agent="nomi" shape={draft.shape} {tone} size={32} live={false} /></button>
			{/each}
		</div>
	</form>
	{#snippet footer()}
		<Button onclick={() => (editing = null)}>{m.action_cancel()}</Button>
		<Button variant="primary" type="submit" form="look-form" loading={busy} disabled={!draft.name.trim() || !draft.role.trim()}>{m.memory_save()}</Button>
	{/snippet}
</Dialog>

<ConfirmDialog open={editing === 'remove'} title={m.member_remove_title({ name })} body={m.member_remove_body({ name })} confirm={m.member_remove()} danger {busy} error={failed} onconfirm={() => void save('remove', {})} onclose={() => (editing = null)} />

<style>
	.ms-who {
		display: flex;
		align-items: center;
		gap: 16px;
	}

	.ms-words {
		min-width: 0;
		flex: 1;
	}

	p {
		margin: 0;
		font-size: var(--nv-text-md);
		line-height: 1.5;
	}

	.ms-quiet {
		font-size: 13px;
		color: var(--nv-text-3);
	}

	.ms-pick {
		width: 220px;
	}

	.ms-form {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.ms-preview {
		align-self: center;
	}

	.ms-looks {
		display: flex;
		flex-wrap: wrap;
		gap: 4px;
	}

	.ms-looks button {
		display: inline-flex;
		width: 44px;
		height: 44px;
		align-items: center;
		justify-content: center;
		padding: 0;
		border: 1px solid transparent;
		border-radius: var(--nv-r-sm);
		background: transparent;
		cursor: pointer;
	}

	.ms-looks button[aria-checked='true'] {
		border-color: var(--nv-border-strong);
		background: var(--nv-surface-hover);
	}

	.ms-looks button:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: 2px;
	}

	@media (max-width: 767px) {
		.ms-who {
			flex-wrap: wrap;
		}

		.ms-pick {
			width: min(220px, calc(100vw - 64px));
		}
	}
</style>
