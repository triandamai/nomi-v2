<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { invalidate, refreshInBackground, settingsPage } from '$lib/settings/popup.svelte';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { clock } from '$lib/clock';
	import { ago } from '$lib/adapters/time';
	import type { DeviceItem } from '$lib/adapters/api';
	import { googleErrorFrom } from '$lib/auth/problems';
	import { sayGoogle } from '$lib/auth/say';
	import { leaveTo } from '$lib/live/leaving';
	import { phoneView } from '$lib/phone.svelte';
	import { deviceName } from '$lib/settings/general';
	import { settingsAction, type Problem, type Sent } from '$lib/settings/action';
	import { getThemeContext } from '$lib/themeContext';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Checkbox from '$lib/ui/primitives/Checkbox.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import OtpInput from '$lib/ui/blocks/OtpInput.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import SettingsGroup from '$lib/ui/blocks/SettingsGroup.svelte';
	import SettingsScreen from '$lib/ui/blocks/SettingsScreen.svelte';
	import ProofFields, { newProof, proofFields, proofReady } from '../ProofFields.svelte';

	let { data } = $props();

	const PATH = '/settings/general';
	const RESTORE_DAYS = 30;
	const time = clock();
	const guess = () => data.phone;
	const phone = phoneView(guess());
	const themes = getThemeContext();
	const theme = $derived(themes?.theme ?? data.theme);
	const locale = getLocale() === 'en' ? 'en-GB' : 'id-ID';
	const day = (at: Date) => new Intl.DateTimeFormat(locale, { day: 'numeric', month: 'short', year: 'numeric', timeZone: time.timeZone }).format(at);
	const hasPassword = $derived(data.methods.password);

	type Open = 'email' | 'password' | 'delete' | null;
	let open = $state<Open>(null);
	let busy = $state<string>();
	let problem = $state<Problem>();
	let proof = $state(newProof(true));

	let newEmail = $state('');
	let sent = $state<Sent | null>(null);
	let code = $state('');
	let next = $state('');
	let confirm = $state('');
	let endOthers = $state(true);
	let soleOwner = $state<{ id: string; name: string }[]>([]);

	function start(which: Exclude<Open, null>) {
		problem = undefined;
		proof = newProof(hasPassword);
		newEmail = code = next = confirm = '';
		sent = null;
		endOthers = true;
		soleOwner = [];
		open = which;
	}
	const close = () => (open = null);

	async function run(name: string, fields: Record<string, string> = {}) {
		busy = name;
		const answer = await settingsAction(PATH, name, fields);
		busy = undefined;
		return answer;
	}

	async function sendEmailCode() {
		const answer = await run('emailStart', { email: newEmail, ...proofFields(proof) });
		if (!answer.ok) return void (problem = answer.problem);
		problem = undefined;
		sent = answer.data.code as Sent;
	}

	async function moveEmail(typed = code) {
		if (!sent || busy) return;
		const answer = await run('emailVerify', { challenge_id: sent.challengeId, code: typed });
		if (!answer.ok) {
			problem = answer.problem;
			code = '';
			return;
		}
		close();
		toasts.show({ kind: 'success', title: m.general_email_changed({ email: String(answer.data.email) }) });
		await invalidate('app:general');
	}

	async function savePassword() {
		const mine = hasPassword ? { current: proof.password } : proofFields(proof);
		const answer = await run('password', { next, confirm, sign_out_others: String(endOthers), ...mine });
		if (!answer.ok) return void (problem = answer.problem);
		close();
		if (answer.data.othersStay) toasts.show({ kind: 'error', title: m.account_password_others_stay() });
		else toasts.show({ kind: 'success', title: answer.data.password === 'set' ? m.general_password_was_set() : m.account_password_changed() });
		await invalidate('app:general');
	}

	async function closeAccount() {
		leaveTo('/sign-in?closed=1');
		const answer = await run('deleteAccount', proofFields(proof));
		if (answer.ok || answer.left) return;
		leaveTo(null);
		soleOwner = answer.soleOwner ?? [];
		problem = answer.problem;
	}

	async function simple(key: string, name: string, said: string, fields: Record<string, string> = {}) {
		busy = key;
		const answer = await settingsAction(PATH, name, fields);
		busy = undefined;
		if (!answer.ok) {
			if (answer.problem) toasts.show({ kind: 'error', title: answer.problem.message });
			return;
		}
		toasts.show({ kind: 'success', title: said });
		await invalidate('app:general');
	}

	const devices = $derived<DeviceItem[]>([...(data.devices ?? [])].sort((a, b) => Number(b.current) - Number(a.current) || Date.parse(b.last_seen_at) - Date.parse(a.last_seen_at)));
	const seen = (device: DeviceItem) => (device.current ? m.account_device_here() : m.account_device_seen({ when: ago(device.last_seen_at, time.now, time.timeZone) }));
	const SHORT = 4;
	let all = $state(false);
	const listed = $derived(all ? devices : devices.slice(0, SHORT));

	const EXPORT_FILE = '/settings/legal/export';
	const megabytes = (bytes: number) => `${(bytes / 1_000_000).toLocaleString(locale, { maximumFractionDigits: 1 })} MB`;
	const job = $derived(data.exportJob);
	const exportSays = $derived(
		job.kind === 'ready'
			? m.legal_settings_export_ready({ size: megabytes(job.sizeBytes), date: day(new Date(job.expiresAt)) })
			: job.kind === 'preparing'
				? m.legal_settings_export_preparing()
				: job.kind === 'failed'
					? m.legal_settings_export_failed()
					: job.kind === 'unavailable'
						? m.account_export_unavailable()
						: m.legal_settings_export_none(),
	);
	async function askExport() {
		busy = 'export';
		const answer = await settingsAction(PATH, 'requestExport');
		busy = undefined;
		if (!answer.ok) toasts.show({ kind: 'error', title: m.legal_settings_export_request_failed() });
		await invalidate('app:general');
	}
	$effect(() => {
		if (job.kind !== 'preparing') return;
		const timer = setInterval(() => void refreshInBackground('app:general'), 15_000);
		return () => clearInterval(timer);
	});

	const comeBackBy = $derived(day(new Date(time.now.getTime() + RESTORE_DAYS * 86_400_000)));

	onMount(() => {
		const params = settingsPage.url.searchParams;
		const linked = params.get('google') === 'linked';
		const failed = googleErrorFrom(params.get('google_error'));
		if (!linked && !failed) return;
		if (linked) toasts.show({ kind: 'success', title: m.general_google_done() });
		if (failed) toasts.show({ kind: 'error', title: sayGoogle(failed) });
		void goto(PATH, { replaceState: true, noScroll: true, keepFocus: true });
	});
</script>

<svelte:head><title>{m.settings_account()} · {m.app_name()}</title></svelte:head>

{#snippet alert()}
	{#if problem && !problem.field}<p class="ac-problem" role="alert">{problem.message}</p>{/if}
{/snippet}

<SettingsScreen title={m.settings_account()} phone={phone.current} {theme} back={{ href: '/settings', label: m.settings_nav() }}>
	<SettingsGroup title={m.account_sign_in()}>
		<SettingRow title={m.general_email()} hint={data.email}>
			{#snippet control()}<Button size="sm" ariaLabel={m.general_email_change_title()} onclick={() => start('email')}>{m.general_password_change()}</Button>{/snippet}
		</SettingRow>
		<SettingRow title={m.general_password()} hint={hasPassword ? undefined : m.general_password_none()}>
			{#snippet control()}<Button size="sm" ariaLabel={hasPassword ? m.general_password_change_title() : undefined} onclick={() => start('password')}>{hasPassword ? m.general_password_change() : m.general_password_add()}</Button>{/snippet}
		</SettingRow>
		{#if data.methods.configured || data.methods.google_email}
			<SettingRow title={m.general_google()} hint={data.methods.google_email ?? undefined}>
				{#snippet control()}
					{#if data.methods.google_email}
						<Button size="sm" loading={busy === 'google'} onclick={() => simple('google', 'unlinkGoogle', m.general_google_removed())}>{m.general_disconnect()}</Button>
					{:else}
						<form method="POST" action="{PATH}?/linkGoogle"><Button size="sm" type="submit">{m.general_connect()}</Button></form>
					{/if}
				{/snippet}
			</SettingRow>
		{/if}
	</SettingsGroup>

	<SettingsGroup title={m.account_devices()} note={data.devices ? undefined : m.general_devices_unloaded()}>
		{#snippet action()}
			{#if devices.length > 1}<Button size="sm" variant="ghost" loading={busy === 'others'} onclick={() => simple('others', 'signOutOthers', m.account_signed_out_others())}>{m.general_sign_out_others()}</Button>{/if}
		{/snippet}
		{#each listed as device (device.id)}
			<SettingRow title={deviceName(device)} hint={seen(device)}>
				{#snippet control()}
					{#if !device.current}<Button size="sm" ariaLabel={m.account_sign_out_named({ name: deviceName(device) })} loading={busy === device.id} onclick={() => simple(device.id, 'signOutDevice', m.account_signed_out_one({ name: deviceName(device) }), { id: device.id })}>{m.account_sign_out()}</Button>{/if}
				{/snippet}
			</SettingRow>
		{/each}
		{#if devices.length > listed.length}<button type="button" class="ac-more" onclick={() => (all = true)}>{m.account_devices_all({ count: devices.length })}</button>{/if}
	</SettingsGroup>

	<SettingsGroup title={m.legal_settings_data()}>
		<SettingRow title={m.legal_settings_export()} hint={exportSays}>
			{#snippet control()}
				{#if job.kind === 'ready'}
					<Button size="sm" href={EXPORT_FILE} download>{m.legal_settings_export_download()}</Button>
				{:else if job.kind !== 'unavailable'}
					<Button size="sm" loading={busy === 'export'} disabled={job.kind === 'preparing'} onclick={askExport}>
						{job.kind === 'preparing' ? m.legal_settings_export_preparing_button() : job.kind === 'failed' ? m.legal_settings_export_again() : m.legal_settings_export_request()}
					</Button>
				{/if}
			{/snippet}
		</SettingRow>
		<SettingRow title={m.general_delete()} hint={m.account_delete_hint()}>
			{#snippet control()}<Button size="sm" variant="danger" onclick={() => start('delete')}>{m.general_delete_button()}</Button>{/snippet}
		</SettingRow>
	</SettingsGroup>
</SettingsScreen>

<Dialog open={open === 'email'} title={sent ? m.general_email_code_title() : m.general_email_change_title()} subtitle={sent ? undefined : m.general_email_change_body()} size="sm" onclose={close}>
	<form
		id="email-form"
		class="ac-form"
		onsubmit={(event) => {
			event.preventDefault();
			void (sent ? moveEmail() : sendEmailCode());
		}}
	>
		{#if sent}
			<p class="ac-say">{m.verify_sub({ email: sent.email, minutes: sent.minutes })}</p>
			<OtpInput label={m.code_label()} digitLabel={(n) => m.code_digit({ n: String(n) })} bind:value={code} autofocus error={problem?.field === 'code' ? problem.message : undefined} disabled={!!busy || !!problem?.ended} oncomplete={(typed) => void moveEmail(typed)} />
		{:else}
			<Input label={m.general_email_new()} type="email" name="email" autocomplete="email" bind:value={newEmail} error={problem?.field === 'email' ? problem.message : undefined} required />
			<ProofFields bind:proof bind:problem action="confirmCode" email={data.email} {hasPassword} disabled={!!busy} />
		{/if}
		{@render alert()}
	</form>
	{#snippet footer()}
		{#if sent}
			<Button onclick={() => ((sent = null), (code = ''), (problem = undefined), (proof = newProof(hasPassword)))}>{m.general_email_other()}</Button>
			{#if !problem?.ended}<Button variant="primary" type="submit" form="email-form" loading={busy === 'emailVerify'} disabled={code.length < 6}>{m.general_email_confirm()}</Button>{/if}
		{:else}
			<Button onclick={close}>{m.action_cancel()}</Button>
			<Button variant="primary" type="submit" form="email-form" loading={busy === 'emailStart'} disabled={!newEmail.trim() || !proofReady(proof)}>{m.account_continue()}</Button>
		{/if}
	{/snippet}
</Dialog>

<Dialog open={open === 'password'} title={hasPassword ? m.general_password_change_title() : m.general_password_set_title()} subtitle={hasPassword ? undefined : m.general_password_set_body()} size="sm" onclose={close}>
	<form
		id="password-form"
		class="ac-form"
		onsubmit={(event) => {
			event.preventDefault();
			void savePassword();
		}}
	>
		{#if hasPassword}
			<input type="email" name="username" autocomplete="username" value={data.email} hidden readonly />
			<Input label={m.general_password_current()} type="password" name="current" autocomplete="current-password" bind:value={proof.password} error={problem?.field === 'current' ? problem.message : undefined} required />
			<a class="ac-link" href={`/forgot-password?email=${encodeURIComponent(data.email)}`}>{m.general_password_forgot()}</a>
		{:else}
			<ProofFields bind:proof bind:problem action="confirmCode" email={data.email} {hasPassword} disabled={!!busy} />
		{/if}
		<Input label={m.general_password_new()} type="password" name="next" autocomplete="new-password" helper={m.register_password_help()} bind:value={next} error={problem?.field === 'next' ? problem.message : undefined} required />
		<Input label={m.general_password_confirm()} type="password" name="confirm" autocomplete="new-password" bind:value={confirm} error={problem?.field === 'confirm' ? problem.message : undefined} required />
		<Checkbox bind:checked={endOthers} label={m.account_password_end_others()} />
		{@render alert()}
	</form>
	{#snippet footer()}
		<Button onclick={close}>{m.action_cancel()}</Button>
		<Button variant="primary" type="submit" form="password-form" loading={busy === 'password'} disabled={!proofReady(proof) || !next || !confirm}>{m.general_password_save()}</Button>
	{/snippet}
</Dialog>

<Dialog open={open === 'delete'} title={m.general_delete_title()} onclose={close}>
	<form
		id="delete-form"
		class="ac-form"
		onsubmit={(event) => {
			event.preventDefault();
			void closeAccount();
		}}
	>
		<ul class="ac-facts">
			<li>{m.account_delete_goes()}</li>
			<li>{m.account_delete_back({ date: comeBackBy })}</li>
			<li>{m.account_delete_kept()}</li>
		</ul>
		{#if soleOwner.length}
			<div class="ac-owner" role="alert">
				<p>{m.general_delete_sole_owner()}</p>
				{#each soleOwner as org (org.id)}<a class="ac-link" href="/settings/workspaces/{org.id}">{org.name}</a>{/each}
			</div>
		{/if}
		<ProofFields bind:proof bind:problem action="deleteCode" email={data.email} {hasPassword} disabled={!!busy} />
		{@render alert()}
	</form>
	{#snippet footer()}
		<Button onclick={close}>{m.phone_general_keep()}</Button>
		<Button variant="danger" type="submit" form="delete-form" loading={busy === 'deleteAccount'} disabled={!proofReady(proof)}>{m.general_delete_confirm()}</Button>
	{/snippet}
</Dialog>

<style>
	.ac-form {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	.ac-say,
	.ac-problem,
	.ac-owner p {
		margin: 0;
		font-size: 13px;
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.ac-problem {
		color: var(--nv-danger);
	}

	.ac-facts {
		display: flex;
		margin: 0;
		flex-direction: column;
		gap: 8px;
		padding-inline-start: 18px;
		list-style: disc;
		font-size: 14px;
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.ac-owner {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 12px;
		border-radius: var(--nv-r-md);
		background: var(--nv-warn-soft);
	}

	.ac-more {
		min-height: 44px;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		font: inherit;
		font-size: 13px;
		text-align: start;
		cursor: pointer;
	}

	.ac-more:hover {
		color: var(--nv-text);
	}

	.ac-link {
		align-self: flex-start;
		font-size: 13px;
		color: var(--nv-text-2);
		text-decoration: underline;
		text-underline-offset: 3px;
	}
</style>
