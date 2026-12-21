<script lang="ts">
	import { enhance } from '$app/forms';
	import { m } from '$lib/paraglide/messages';
	import type { ConfigField, ConfigSection } from '$lib/admin/api';
	import {
		DEFAULT_AUTH_ALLOWED_DOMAINS,
		authAccessToggleOn,
		formatAllowedDomains,
		parseAllowedDomains,
		sectionLabel,
	} from '$lib/admin/configuration';
	import FormSection from '$lib/ds/admin/FormSection.svelte';
	import Notice from '$lib/ds/admin/Notice.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import TextField from '$lib/ds/inputs/TextField.svelte';
	import Toggle from '$lib/ds/inputs/Toggle.svelte';
	import Status from '$lib/ds/status/Status.svelte';
	import Tag from '$lib/ds/status/Tag.svelte';

	type SaveFeedback = { ok: true } | { ok: false; detail?: string } | null;

	type Props = {
		section: ConfigSection;
		canManage: boolean;
		feedback: SaveFeedback;
	};
	let { section, canManage, feedback }: Props = $props();

	const label = $derived(sectionLabel(section.name));
	const fieldsByName = $derived(new Map(section.fields.map((f) => [f.name, f])));

	const initialReg = () => authAccessToggleOn(new Map(section.fields.map((f) => [f.name, f])), 'disable_registration');
	const initialLogin = () => authAccessToggleOn(new Map(section.fields.map((f) => [f.name, f])), 'disable_login');
	const initialAllowed = () => {
		const field = section.fields.find((f) => f.name === 'allowed_domains');
		return field?.source === 'saved' ? formatAllowedDomains(field.value) : '';
	};

	let disableRegistration = $state(initialReg());
	let disableLogin = $state(initialLogin());
	let allowedDomains = $state(initialAllowed());
	let saving = $state(false);

	const regField = $derived(fieldsByName.get('disable_registration'));
	const loginField = $derived(fieldsByName.get('disable_login'));
	const allowedField = $derived(fieldsByName.get('allowed_domains'));
	const envAllowed = $derived(allowedField?.source === 'environment' ? formatAllowedDomains(allowedField.value) : '');

	const effectiveDomains = $derived(parseAllowedDomains(allowedDomains.trim() || envAllowed || DEFAULT_AUTH_ALLOWED_DOMAINS));

	const savedRegOff = $derived(authAccessToggleOn(fieldsByName, 'disable_registration'));
	const savedLoginOff = $derived(authAccessToggleOn(fieldsByName, 'disable_login'));
	const savedRestricted = $derived(savedRegOff || savedLoginOff);
	const savedStatusLabel = $derived(
		savedRegOff && savedLoginOff
			? m.admin_cfg_auth_access_status_both_off()
			: savedRegOff
				? m.admin_cfg_auth_access_status_reg_off()
				: savedLoginOff
					? m.admin_cfg_auth_access_status_login_off()
					: m.admin_cfg_auth_access_status_open(),
	);

	const sourceText = (field: ConfigField | undefined) => {
		if (!field || field.source === 'none') return m.admin_config_from_none();
		if (field.source === 'saved') return m.admin_config_from_saved();
		return m.admin_config_from_env({ env: field.env ?? '' });
	};
</script>

{#snippet footer()}
	<Button variant="inverse" label={m.admin_save()} type="submit" loading={saving} />
{/snippet}

<form
	method="POST"
	action="?/save"
	use:enhance={() => {
		saving = true;
		return async ({ update }) => {
			saving = false;
			await update({ reset: false });
		};
	}}
>
	<input type="hidden" name="section" value={section.name} />
	<input type="hidden" name="value_disable_registration" value={disableRegistration ? 'on' : 'off'} />
	<input type="hidden" name="value_disable_login" value={disableLogin ? 'on' : 'off'} />

	<FormSection title={label.title} description={label.description} footer={canManage ? footer : undefined}>
		{#snippet aside()}
			<Status kind={savedRestricted ? 'attention' : 'live'} label={savedStatusLabel} />
		{/snippet}

		<div class="flex flex-col gap-3">
			<div class="flex items-start justify-between gap-3 rounded-sm border border-border bg-surface p-3.5">
				<div class="flex min-w-0 flex-1 flex-col gap-1">
					<span class="text-ui font-medium text-text">{m.admin_cfg_auth_access_disable_registration()}</span>
					<p class="text-caption text-text-2">{m.admin_cfg_auth_access_disable_registration_desc()}</p>
					<span class="text-label text-text-3">{sourceText(regField)}</span>
				</div>
				<div class="shrink-0 pt-0.5">
					<Toggle
						label={m.admin_cfg_auth_access_disable_registration()}
						bind:checked={disableRegistration}
						disabled={!canManage}
					/>
				</div>
			</div>

			<div class="flex items-start justify-between gap-3 rounded-sm border border-border bg-surface p-3.5">
				<div class="flex min-w-0 flex-1 flex-col gap-1">
					<span class="text-ui font-medium text-text">{m.admin_cfg_auth_access_disable_login()}</span>
					<p class="text-caption text-text-2">{m.admin_cfg_auth_access_disable_login_desc()}</p>
					<span class="text-label text-text-3">{sourceText(loginField)}</span>
				</div>
				<div class="shrink-0 pt-0.5">
					<Toggle
						label={m.admin_cfg_auth_access_disable_login()}
						bind:checked={disableLogin}
						disabled={!canManage}
					/>
				</div>
			</div>
		</div>

		<div class="flex flex-col gap-2">
			<TextField
				label={m.admin_cfg_auth_access_allowed_domains()}
				name="value_allowed_domains"
				bind:value={allowedDomains}
				placeholder={envAllowed || DEFAULT_AUTH_ALLOWED_DOMAINS}
				helper={m.admin_cfg_auth_access_allowed_domains_helper()}
				mono
				disabled={!canManage}
				autocomplete="off"
			/>
			<div class="flex flex-wrap items-center gap-1.5">
				{#each effectiveDomains as domain (domain)}
					<Tag kind="neutral" label="@{domain}" />
				{/each}
			</div>
		</div>

		{#if disableRegistration || disableLogin}
			<Notice
				kind="warning"
				text={m.admin_cfg_auth_access_effective_note({
					domains: effectiveDomains.map((d) => `@${d}`).join(', '),
				})}
			/>
		{/if}

		{#if feedback}
			<Notice
				kind={feedback.ok ? 'success' : 'error'}
				text={feedback.ok ? m.admin_config_saved() : m.admin_config_save_failed()}
				detail={!feedback.ok ? feedback.detail : undefined}
			/>
		{/if}
	</FormSection>
</form>
