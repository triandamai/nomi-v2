<script lang="ts">
	import { onMount } from 'svelte';
	import { Plus, X } from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { getAccountContext } from '$lib/accountContext';
	import { invalidate, settingsPage } from '$lib/settings/popup.svelte';
	import { settingsAction } from '$lib/settings/action';
	import { m } from '$lib/paraglide/messages';
	import type { OrgRole } from '$lib/adapters/api';
	import { ROLE_NAME } from '$lib/settings/workspaces';
	import { canLeave, inviteRows, isManager, memberRows, type MemberRow } from '$lib/settings/workspace';
	import { phoneView } from '$lib/phone.svelte';
	import { getThemeContext } from '$lib/themeContext';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Tabs from '$lib/ui/primitives/Tabs.svelte';
	import ConfirmDialog from '$lib/ui/blocks/ConfirmDialog.svelte';
	import Face from '$lib/ui/blocks/Face.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import SettingsGroup from '$lib/ui/blocks/SettingsGroup.svelte';
	import SettingsScreen from '$lib/ui/blocks/SettingsScreen.svelte';
	import WorkspaceBrandKitSection from './WorkspaceBrandKitSection.svelte';
	import WorkspaceSupportSection from './WorkspaceSupportSection.svelte';

	let { data } = $props();

	const guess = () => data.phone;
	const phone = phoneView(guess());
	const themes = getThemeContext();
	const theme = $derived(themes?.theme ?? data.theme);
	const detail = $derived(data.detail);
	const path = $derived(`/settings/workspaces/${detail.id}`);
	const manager = $derived(isManager(detail.my_role));
	const owner = $derived(detail.my_role === 'owner');
	const now = new Date();
	const members = $derived(memberRows(detail, now));
	const invites = $derived(manager ? inviteRows(detail.invites, now) : []);
	const roleName = (role: OrgRole) => ROLE_NAME[role]();

	const account = getAccountContext();
	const choices = $derived(data.workspaces.some((one) => one.id === detail.id) ? data.workspaces.map((one) => ({ value: one.id, label: one.name })) : [{ value: detail.id, label: detail.name }, ...data.workspaces.map((one) => ({ value: one.id, label: one.name }))]);
	let chosen = $derived(detail.id);

	async function choose(id: string) {
		await account?.chooseWorkspace(id);
		await goto(`/settings/workspaces/${id}`, { replaceState: true, noScroll: true });
	}

	async function create() {
		busy = true;
		const answer = await settingsAction('/settings/workspaces', 'create', { name });
		busy = false;
		if (!answer.ok) return void (askError = answer.problem?.message ?? m.workspace_create_failed());
		stop();
		toasts.show({ kind: 'success', title: m.workspace_created({ name: name.trim() }) });
		await choose((answer.data.created as { id: string }).id);
	}

	onMount(() => {
		const params = settingsPage.url.searchParams;
		const [left, closed] = [params.get('left'), params.get('closed')];
		if (!left && !closed) return;
		toasts.show({ kind: 'success', title: left ? m.workspace_left({ name: left }) : m.workspace_closed({ name: closed ?? '' }) });
		void goto(settingsPage.url.pathname, { replaceState: true, noScroll: true, keepFocus: true });
	});

	let tab = $state('members');
	const tabs = $derived([
		{ value: 'members', label: m.workspace_members_title() },
		{ value: 'brand', label: m.workspace_brand_kit() },
		...(data.support?.enabled ? [{ value: 'support', label: m.workspace_support() }] : []),
		{ value: 'general', label: m.workspace_general() },
	]);

	type Ask = 'create' | 'rename' | 'leave' | 'close' | { remove: MemberRow } | null;
	let ask = $state<Ask>(null);
	let busy = $state(false);
	let askError = $state<string>();
	let name = $state('');
	const removing = $derived(ask !== null && typeof ask === 'object' ? ask.remove : null);

	function start(what: Exclude<Ask, null>) {
		askError = undefined;
		name = what === 'rename' ? detail.name : '';
		ask = what;
	}
	const stop = () => (ask = null);

	async function answerAsk(action: string, fields: Record<string, string>, said?: string) {
		busy = true;
		const answer = await settingsAction(path, action, fields);
		busy = false;
		if (!answer.ok) return void (askError = answer.problem?.message);
		stop();
		if (said) toasts.show({ kind: 'success', title: said });
		await Promise.all([invalidate('app:workspace'), invalidate('app:shell')]);
	}

	async function act(action: string, fields: Record<string, string>, said: string) {
		const answer = await settingsAction(path, action, fields);
		if (answer.ok) toasts.show({ kind: 'success', title: said });
		else if (answer.problem) toasts.show({ kind: 'error', title: answer.problem.message });
		await invalidate('app:workspace');
	}

	let emails = $state('');
	let role = $state('member');
	let inviting = $state(false);
	let inviteError = $state<string>();
	async function invite() {
		if (inviting) return;
		inviting = true;
		inviteError = undefined;
		const answer = await settingsAction(path, 'invite', { emails, role });
		inviting = false;
		if (!answer.ok) return void (inviteError = answer.problem?.message);
		const { sent, failed } = answer.data as { sent: number; failed: { email: string; message: string }[] };
		if (sent) toasts.show({ kind: 'success', title: sent === 1 ? m.workspace_invited_one() : m.workspace_invited_many({ count: sent }) });
		emails = failed.map((one) => one.email).join(', ');
		inviteError = failed.length ? failed.map((one) => `${one.email}: ${one.message}`).join(' · ') : undefined;
		if (sent) await invalidate('app:workspace');
	}

	async function copyLink(code: string) {
		const link = `${settingsPage.url.origin}/invite/${encodeURIComponent(code)}`;
		const copied = await navigator.clipboard?.writeText(link).then(() => true, () => false);
		toasts.show(copied ? { kind: 'success', title: m.workspace_link_copied() } : { kind: 'error', title: m.workspace_link_copy_failed(), detail: link });
	}
</script>

<svelte:head><title>{detail.name} · {m.app_name()}</title></svelte:head>

<SettingsScreen title={m.settings_workspace_settings()} phone={phone.current} {theme} back={{ href: '/settings', label: m.settings_nav() }}>
	<div class="ws-which" data-no-draft>
		<Face name={detail.name} square size={36} />
		<div class="ws-choose"><Select ariaLabel={m.workspace_switcher()} options={choices} bind:value={chosen} onchange={choose} /></div>
		<Button variant="ghost" onclick={() => start('create')}><Icon icon={Plus} size={16} />{m.workspace_new()}</Button>
	</div>
	<Tabs options={tabs} value={tab} ariaLabel={detail.name} onchange={(value) => (tab = value)} />

	{#if tab === 'members'}
		{#if manager}
			<form
				class="ws-invite"
				data-no-draft
				onsubmit={(event) => {
					event.preventDefault();
					void invite();
				}}
			>
				<div class="ws-emails"><Input label={m.workspace_invite_title()} name="emails" inputmode="email" autocomplete="off" placeholder={m.workspace_invite_placeholder()} bind:value={emails} error={inviteError} /></div>
				<div><Select label={m.workspace_invite_role()} options={[{ value: 'member', label: roleName('member') }, { value: 'admin', label: roleName('admin') }]} bind:value={role} /></div>
				<div class="ws-send"><Button type="submit" variant="primary" loading={inviting} disabled={!emails.trim()}>{m.workspace_invite_send_one()}</Button></div>
			</form>
		{/if}
		<SettingsGroup>
			{#each members as member (member.id)}
				<SettingRow title={member.you ? `${member.name} (${m.workspace_you()})` : member.name} hint={member.meta}>
					{#snippet media()}<Face name={member.name} src={member.avatar} />{/snippet}
					{#snippet control()}
						{#if member.roleOptions.length}
							<span class="ws-role">
								<Select
									ariaLabel={m.workspace_role_of({ name: member.name })}
									options={member.roleOptions.map((one) => ({ value: one, label: roleName(one) }))}
									value={member.role}
									onchange={(next) => act('role', { user: member.id, role: next }, m.workspace_role_changed({ name: member.name, role: roleName(next as OrgRole) }))}
								/>
							</span>
						{:else}
							<span class="ws-quiet">{roleName(member.role)}</span>
						{/if}
						{#if member.canRemove}<Button size="sm" variant="ghost" iconOnly ariaLabel={m.workspace_remove_named({ name: member.name })} onclick={() => start({ remove: member })}><Icon icon={X} size={16} /></Button>{/if}
					{/snippet}
				</SettingRow>
			{/each}
			{#each invites as one (one.code)}
				<SettingRow title={one.email} hint={`${m.workspace_pending({ role: roleName(one.role) })} · ${one.meta}`}>
					{#snippet media()}<Face name={one.email} />{/snippet}
					{#snippet control()}
						<Button size="sm" onclick={() => copyLink(one.code)}>{m.workspace_copy_link()}</Button>
						<Button size="sm" variant="ghost" iconOnly ariaLabel={m.workspace_revoke_named({ email: one.email })} onclick={() => act('revoke', { code: one.code }, m.workspace_revoked({ email: one.email }))}><Icon icon={X} size={16} /></Button>
					{/snippet}
				</SettingRow>
			{/each}
		</SettingsGroup>
	{:else if tab === 'brand'}
		<WorkspaceBrandKitSection orgId={detail.id} canManage={manager} initialKits={data.brandKits ?? []} initialError={data.brandKitsError ?? ''} />
	{:else if tab === 'support' && data.support}
		<WorkspaceSupportSection {path} canManage={data.support.can_manage} keys={data.support.keys} />
	{:else}
		<SettingsGroup>
			<SettingRow title={m.workspace_name()} hint={detail.name}>
				{#snippet control()}{#if manager}<Button size="sm" onclick={() => start('rename')}>{m.workspace_rename()}</Button>{/if}{/snippet}
			</SettingRow>
			<SettingRow title={m.workspace_leave_title()} hint={canLeave(detail) ? m.workspace_leave_body() : m.workspace_leave_last_owner()}>
				{#snippet control()}<Button size="sm" disabled={!canLeave(detail)} onclick={() => start('leave')}>{m.workspace_leave_action()}</Button>{/snippet}
			</SettingRow>
			{#if owner}
				<SettingRow title={m.workspace_close()} hint={m.workspace_close_hint()}>
					{#snippet control()}<Button size="sm" variant="danger" onclick={() => start('close')}>{m.workspace_close_action()}</Button>{/snippet}
				</SettingRow>
			{/if}
		</SettingsGroup>
	{/if}
</SettingsScreen>

<ConfirmDialog open={ask === 'create'} title={m.workspace_create_title()} confirm={m.workspace_create_action()} {busy} disabled={!name.trim()} onconfirm={create} onclose={stop}>
	<Input label={m.workspace_name()} name="name" bind:value={name} error={askError} required />
</ConfirmDialog>
<ConfirmDialog
	open={ask === 'rename'}
	title={m.workspace_rename_title()}
	confirm={m.workspace_rename_save()}
	{busy}
	disabled={!name.trim() || name.trim() === detail.name}
	onconfirm={() => void answerAsk('rename', { name }, m.workspace_renamed({ name: name.trim() }))}
	onclose={stop}
>
	<Input label={m.workspace_name()} name="name" bind:value={name} error={askError} required />
</ConfirmDialog>
<ConfirmDialog
	open={removing !== null}
	title={m.workspace_remove_title({ name: removing?.name ?? '' })}
	body={m.workspace_remove_body()}
	confirm={m.workspace_remove()}
	danger
	{busy}
	error={askError}
	onconfirm={() => removing && void answerAsk('remove', { user: removing.id }, m.workspace_removed({ name: removing.name }))}
	onclose={stop}
/>
<ConfirmDialog open={ask === 'leave'} title={m.workspace_leave({ name: detail.name })} body={m.workspace_leave_body()} confirm={m.workspace_leave_action()} danger {busy} error={askError} onconfirm={() => void answerAsk('leave', {})} onclose={stop} />
<ConfirmDialog
	open={ask === 'close'}
	title={m.workspace_close_title({ name: detail.name })}
	body={m.workspace_close_body()}
	confirm={m.workspace_close_action()}
	danger
	{busy}
	disabled={name.trim() !== detail.name}
	error={askError}
	onconfirm={() => void answerAsk('close', { name })}
	onclose={stop}
>
	<Input label={m.workspace_close_type({ name: detail.name })} name="name" autocomplete="off" bind:value={name} />
</ConfirmDialog>

<style>
	.ws-which {
		display: flex;
		align-items: center;
		gap: 10px;
	}

	.ws-choose {
		min-width: 0;
		max-width: 320px;
		flex: 1;
	}

	.ws-invite {
		display: grid;
		grid-template-columns: minmax(0, 1fr) 140px auto;
		align-items: start;
		gap: 8px;
	}

	.ws-send {
		padding-top: 24px;
	}

	.ws-role {
		width: 120px;
	}

	.ws-quiet {
		font-size: 13px;
		color: var(--nv-text-3);
	}

	@media (max-width: 767px) {
		.ws-invite {
			grid-template-columns: minmax(0, 1fr) auto;
		}

		.ws-emails {
			grid-column: 1 / -1;
		}
	}
</style>
