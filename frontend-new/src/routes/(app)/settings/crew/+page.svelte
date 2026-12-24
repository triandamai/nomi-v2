<script lang="ts">
	import { invalidate, settingsPage } from '$lib/settings/popup.svelte';
	import { settingsAction } from '$lib/settings/action';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { crewOf } from '$lib/adapters/shell';
	import { dayMonth } from '$lib/settings/profile';
	import { chatChoices, codingChoices, codingValue } from '$lib/settings/models';
	import { crewGroups, modelRole, type CrewGroupKey } from '$lib/settings/crew';
	import type { CrewMember } from '$lib/adapters/api';
	import { phoneView } from '$lib/phone.svelte';
	import { getThemeContext } from '$lib/themeContext';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Face from '$lib/ui/blocks/Face.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import SettingsGroup from '$lib/ui/blocks/SettingsGroup.svelte';
	import SettingsScreen from '$lib/ui/blocks/SettingsScreen.svelte';
	import { isAgentShape, isAgentTone } from '$lib/ds/agents/shapes';
	import MemberScreen from './MemberScreen.svelte';

	let { data } = $props();

	const PATH = '/settings/crew';
	const language = getLocale();
	const guess = () => data.phone;
	const phone = phoneView(guess());
	const themes = getThemeContext();
	const theme = $derived(themes?.theme ?? data.theme);
	const GROUPS: Record<CrewGroupKey, () => string> = { core: m.crew_group_core, specialists: m.crew_group_specialists, custom: m.crew_group_custom };

	const groups = $derived(crewGroups(data.members, ''));
	const member = $derived(data.members.find((one) => one.agent_type === settingsPage.url.searchParams.get('member')));
	const role = $derived(member ? modelRole(member.agent_type) : null);
	const choices = $derived(role === 'chat' && data.options ? chatChoices(data.options.groups) : role === 'coding' && data.models ? codingChoices(data.models) : []);
	const savedModel = $derived(role === 'chat' ? (data.options?.current?.key ?? '') : role === 'coding' && data.models ? codingValue(data.models.coding) : '');
	let chosenModel = $derived(savedModel);

	const stateOf = (one: CrewMember) => (one.state === 'working' ? m.crew_state_working() : one.state === 'waiting' ? m.crew_state_waiting() : undefined);
	const stepsIn = (one: CrewMember) => (one.agent_type === 'chitchat' ? m.crew_steps_nomi() : one.agent_type === 'supervisor' ? m.crew_steps_supervisor() : m.crew_steps_in({ name: one.name }));

	async function choose(value: string) {
		const answer = await settingsAction('/settings/models', role === 'chat' ? 'setDefault' : 'setCoding', role === 'chat' ? { key: value } : { value });
		if (!answer.ok) {
			chosenModel = savedModel;
			return void toasts.show({ kind: 'error', title: m.general_save_failed(), detail: answer.problem?.message });
		}
		await invalidate('app:crew');
	}

	let restoring = $state<number>();
	async function restore(version: number) {
		restoring = version;
		const answer = await settingsAction(PATH, 'restore', { version: String(version) });
		restoring = undefined;
		if (!answer.ok) return void (answer.problem && toasts.show({ kind: 'error', title: answer.problem.message }));
		toasts.show({ kind: 'success', title: m.crew_version_restored({ version }) });
		await invalidate('app:crew');
	}
</script>

<svelte:head><title>{member?.name ?? m.settings_crew()} · {m.app_name()}</title></svelte:head>

{#snippet face(one: CrewMember, size: 32 | 96)}
	{@const agent = one.is_dynamic ? undefined : crewOf(one.agent_type)}
	{#if agent}<Mascot {agent} {size} live />{:else if isAgentShape(one.shape) && isAgentTone(one.tone)}<Mascot agent="nomi" shape={one.shape} tone={one.tone} {size} live />{:else}<Face name={one.name} {size} />{/if}
{/snippet}

{#if member}
	<MemberScreen {member} opened={data.opened} phone={phone.current} {theme} status={member.status || stateOf(member) || stepsIn(member)} {face}>
		{#snippet model()}
			{#if choices.length}
				<SettingRow title={m.crew_model()} hint={role === 'chat' ? m.crew_model_nomi() : m.models_coding_body()}>
					{#snippet control()}<span class="cr-pick"><Select ariaLabel={m.crew_model()} options={choices} bind:value={chosenModel} onchange={choose} /></span>{/snippet}
				</SettingRow>
			{/if}
		{/snippet}
		{#snippet extra()}
			{#if member.agent_type === 'personality' && data.personality}
				<SettingsGroup title={m.crew_versions()} note={data.personality.length ? undefined : m.crew_versions_empty()}>
					{#each data.personality as one (one.version)}
						<SettingRow title={one.description || `v${one.version}`} hint={`v${one.version} · ${dayMonth(new Date(one.created_at), language)}`}>
							{#snippet control()}
								{#if one.is_current}<span class="cr-quiet">{m.crew_version_current()}</span>{:else}<Button size="sm" loading={restoring === one.version} onclick={() => restore(one.version)}>{m.crew_version_restore()}</Button>{/if}
							{/snippet}
						</SettingRow>
					{/each}
				</SettingsGroup>
			{/if}
		{/snippet}
	</MemberScreen>
{:else}
	<SettingsScreen title={m.settings_crew()} phone={phone.current} {theme} back={{ href: '/settings', label: m.settings_nav() }}>
		{#each groups as group (group.key)}
			<SettingsGroup title={groups.length > 1 ? GROUPS[group.key]() : undefined}>
				{#each group.members as one (one.agent_type)}
					<SettingRow title={one.name} hint={one.role} href="{PATH}?member={encodeURIComponent(one.agent_type)}">
						{#snippet media()}{@render face(one, 32)}{/snippet}
						{#snippet control()}{#if stateOf(one)}<span class="cr-quiet">{stateOf(one)}</span>{/if}{/snippet}
					</SettingRow>
				{/each}
			</SettingsGroup>
		{/each}
	</SettingsScreen>
{/if}

<style>
	.cr-quiet {
		font-size: 13px;
		color: var(--nv-text-3);
	}

	.cr-pick {
		width: 240px;
	}

	@media (max-width: 767px) {
		.cr-pick {
			width: min(240px, calc(100vw - 32px));
		}
	}
</style>
