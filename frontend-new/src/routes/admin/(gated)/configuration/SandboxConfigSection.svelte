<script lang="ts">
	import { PlugZap } from '@lucide/svelte';
	import { enhance } from '$app/forms';
	import { m } from '$lib/paraglide/messages';
	import type { ConfigField, ConfigSection } from '$lib/admin/api';
	import {
		fieldLabel,
		isSandboxProvider,
		partitionSandboxFields,
		sandboxFieldsMissing,
		sandboxProviderEnabled,
		sandboxProviderLabel,
		sandboxTestNotice,
		sectionLabel,
		type SandboxProvider,
		type SandboxTestFeedback,
	} from '$lib/admin/configuration';
	import FormSection from '$lib/ds/admin/FormSection.svelte';
	import Notice from '$lib/ds/admin/Notice.svelte';
	import SecretField from '$lib/ds/admin/SecretField.svelte';
	import Select from '$lib/ds/admin/Select.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Segmented from '$lib/ds/inputs/Segmented.svelte';
	import Tabs from '$lib/ds/inputs/Tabs.svelte';
	import TextField from '$lib/ds/inputs/TextField.svelte';
	import Toggle from '$lib/ds/inputs/Toggle.svelte';
	import Status from '$lib/ds/status/Status.svelte';
	import Tag from '$lib/ds/status/Tag.svelte';

	type SaveFeedback = { ok: true } | { ok: false; detail?: string } | null;

	type Props = {
		section: ConfigSection;
		canManage: boolean;
		feedback: SaveFeedback;
		testFeedback?: SandboxTestFeedback;
	};
	let { section, canManage, feedback, testFeedback = null }: Props = $props();

	let testing = $state(false);
	const testNotice = $derived(testFeedback?.ok ? sandboxTestNotice(testFeedback.result) : null);

	const label = $derived(sectionLabel(section.name));
	const fieldsByName = $derived(new Map(section.fields.map((field) => [field.name, field])));
	const partitioned = $derived(partitionSandboxFields(section.fields));

	const savedEnabled = $derived(fieldsByName.get('enabled')?.value === 'on');
	const savedProvider = $derived<SandboxProvider>(
		isSandboxProvider(fieldsByName.get('provider')?.value) ? (fieldsByName.get('provider')?.value as SandboxProvider) : 'boat',
	);
	const savedProviderEnabled = $derived<Record<SandboxProvider, boolean>>({
		boat: sandboxProviderEnabled(fieldsByName, 'boat'),
		nirvana: sandboxProviderEnabled(fieldsByName, 'nirvana'),
		fly: sandboxProviderEnabled(fieldsByName, 'fly'),
	});
	const savedOn = $derived(savedEnabled && savedProviderEnabled[savedProvider]);
	const savedStatus = $derived.by(() => {
		const provider = sandboxProviderLabel(savedProvider);
		if (!savedOn) return { kind: 'idle' as const, label: m.admin_cfg_sandbox_status_off() };
		if (sandboxFieldsMissing(fieldsByName, savedProvider).length > 0) return { kind: 'attention' as const, label: m.admin_cfg_sandbox_status_not_set_up({ provider }) };
		return { kind: 'live' as const, label: m.admin_cfg_sandbox_status_on({ provider }) };
	});

	const initialEnabled = () => section.fields.find((field) => field.name === 'enabled')?.value === 'on';
	const initialProvider = (): SandboxProvider => {
		const raw = section.fields.find((field) => field.name === 'provider')?.value;
		return isSandboxProvider(raw) ? raw : 'boat';
	};
	const initialProviderEnabled = (): Record<SandboxProvider, boolean> => {
		const map = new Map(section.fields.map((field) => [field.name, field]));
		return {
			boat: sandboxProviderEnabled(map, 'boat'),
			nirvana: sandboxProviderEnabled(map, 'nirvana'),
			fly: sandboxProviderEnabled(map, 'fly'),
		};
	};

	let sandboxEnabled = $state(initialEnabled());
	let activeProvider = $state<SandboxProvider>(initialProvider());
	let selectedProvider = $state<SandboxProvider>(initialProvider());
	let providerEnabled = $state<Record<SandboxProvider, boolean>>(initialProviderEnabled());

	const activeMissing = $derived(sandboxFieldsMissing(fieldsByName, activeProvider).map((name) => fieldLabel(section.name, name)));

	const visibleProviders = $derived.by(() => {
		const supported = partitioned.providers.filter((group) => group.enabledField !== undefined || group.fields.length > 0);
		return supported.length > 0 ? supported : partitioned.providers;
	});

	const providerOptions = $derived(
		visibleProviders.map((group) => ({
			value: group.spec.id,
			label: sandboxProviderLabel(group.spec.id),
		})),
	);

	function selectActiveProvider(next: string) {
		if (!isSandboxProvider(next)) return;
		activeProvider = next;
		selectedProvider = next;
	}

	const source = (field: ConfigField) =>
		field.source === 'saved'
			? m.admin_config_from_saved()
			: field.source === 'environment'
				? m.admin_config_from_env({ env: field.env ?? '' })
				: m.admin_config_from_none();

	const secretStatus = (field: ConfigField) =>
		field.source === 'saved'
			? m.admin_config_secret_saved()
			: field.source === 'environment'
				? m.admin_config_secret_env({ env: field.env ?? '' })
				: m.admin_config_secret_none();
</script>

{#snippet fieldControl(field: ConfigField)}
	{#if field.kind === 'secret'}
		<SecretField label={fieldLabel(section.name, field.name)} name="value_{field.name}" set={field.set} status={secretStatus(field)} disabled={!canManage} />
	{:else if field.kind === 'choice'}
		<Select
			label={fieldLabel(section.name, field.name)}
			name="value_{field.name}"
			value={field.source === 'saved' ? (field.value ?? '') : ''}
			options={[
				{
					value: '',
					label: field.source === 'environment' && field.value ? m.admin_config_env_value({ value: field.value }) : m.admin_config_choice_default(),
				},
				...(field.choices ?? []).map((choice) => ({ value: choice, label: choice })),
			]}
			helper={source(field)}
			mono
			disabled={!canManage}
		/>
	{:else}
		<TextField
			label={fieldLabel(section.name, field.name)}
			name="value_{field.name}"
			value={field.source === 'saved' ? (field.value ?? '') : ''}
			placeholder={field.source === 'environment' ? (field.value ?? undefined) : undefined}
			helper={source(field)}
			mono={field.kind !== 'text'}
			disabled={!canManage}
			autocomplete="off"
		/>
	{/if}
{/snippet}

{#snippet footer()}
	<Button
		label={testing ? m.admin_cfg_sandbox_test_running() : m.admin_cfg_sandbox_test()}
		variant="secondary"
		iconStart={PlugZap}
		loading={testing}
		onclick={(event) => {
			const owner = (event.currentTarget as HTMLElement).closest('form');
			owner?.requestSubmit(owner.querySelector<HTMLButtonElement>('button[data-test]'));
		}}
	/>
	<Button label={m.admin_save()} variant="inverse" type="submit" disabled={testing} />
{/snippet}

<form
	method="POST"
	action="?/save"
	use:enhance={({ action }) => {
		testing = action.search === '?/test';
		return async ({ update }) => {
			await update({ reset: false });
			testing = false;
		};
	}}
>
	<input type="hidden" name="section" value={section.name} />
	<input type="hidden" name="value_enabled" value={sandboxEnabled ? 'on' : 'off'} />
	<input type="hidden" name="value_provider" value={activeProvider} />
	<button type="submit" formaction="?/test" data-test hidden tabindex="-1" aria-hidden="true"></button>

	<FormSection title={label.title} description={label.description} footer={canManage ? footer : undefined}>
		{#snippet aside()}
			<Status kind={savedStatus.kind} label={savedStatus.label} />
		{/snippet}

		<div class="flex flex-wrap items-center justify-between gap-4 rounded-sm border border-border bg-surface p-3.5">
			<div class="flex items-center gap-3">
				<Toggle label={fieldLabel(section.name, 'enabled')} bind:checked={sandboxEnabled} disabled={!canManage} />
				<span class="text-ui font-medium text-text">{fieldLabel(section.name, 'enabled')}</span>
			</div>

			<div class="flex flex-wrap items-center gap-2.5">
				<span class="text-caption font-medium text-text-2">{m.admin_cfg_sandbox_active_provider()}</span>
				{#if canManage}
					<div class="max-w-full overflow-x-auto">
						<Segmented
							label={m.admin_cfg_sandbox_active_provider()}
							options={providerOptions}
							value={activeProvider}
							surface="bg"
							onchange={selectActiveProvider}
						/>
					</div>
				{:else}
					<Tag kind="neutral" label={sandboxProviderLabel(activeProvider)} />
				{/if}
			</div>
		</div>

		{#if sandboxEnabled && !providerEnabled[activeProvider]}
			<Notice kind="info" text={m.admin_cfg_sandbox_active_disabled_warning({ provider: sandboxProviderLabel(activeProvider) })} />
		{:else if sandboxEnabled && activeMissing.length > 0}
			<Notice kind="warning" text={m.admin_cfg_sandbox_missing({ provider: sandboxProviderLabel(activeProvider) })} detail={activeMissing.join('\n')} />
		{/if}

		<div class="flex flex-col gap-4">
			<Tabs label={m.admin_cfg_sandbox_provider_config()} tabs={providerOptions} bind:value={selectedProvider} />

			{#each visibleProviders as group (group.spec.id)}
				{@const providerName = sandboxProviderLabel(group.spec.id)}
				{@const isOn = providerEnabled[group.spec.id]}
				<div class:hidden={selectedProvider !== group.spec.id} class="flex flex-col gap-4">
					{#if group.enabledField}
						<input type="hidden" name="value_{group.spec.enabledField}" value={isOn ? 'on' : 'off'} />
					{/if}

					<div class="flex flex-wrap items-center justify-between gap-3 rounded-sm border border-border bg-surface px-3.5 py-2.5">
						<div class="flex flex-wrap items-center gap-2">
							<span class="text-ui font-medium text-text">{providerName}</span>
							<Tag kind={isOn ? 'go' : 'neutral'} label={isOn ? m.admin_cfg_sandbox_provider_on() : m.admin_cfg_sandbox_provider_off()} />
							{#if activeProvider === group.spec.id}
								<Tag kind="go" label={m.admin_cfg_sandbox_provider_active()} />
							{/if}
						</div>

						<div class="flex items-center gap-2.5">
							<span class="text-caption text-text-2">{m.admin_cfg_sandbox_provider_toggle({ provider: providerName })}</span>
							<Toggle
								label={m.admin_cfg_sandbox_provider_toggle({ provider: providerName })}
								bind:checked={providerEnabled[group.spec.id]}
								disabled={!canManage}
							/>
						</div>
					</div>

					<div class={['grid gap-4 sm:grid-cols-2', !isOn && 'opacity-60']}>
						{#each group.fields as field (field.name)}
							{@render fieldControl(field)}
						{/each}
					</div>
				</div>
			{/each}
		</div>

		{#if partitioned.shared.length > 0}
			<div class="flex flex-col gap-3 border-t border-border pt-4">
				<h3 class="text-caption font-medium text-text-2">{m.admin_cfg_sandbox_shared()}</h3>
				<div class="grid gap-4 sm:grid-cols-2">
					{#each partitioned.shared as field (field.name)}
						{@render fieldControl(field)}
					{/each}
				</div>
			</div>
		{/if}

		{#if canManage}
			<p class="text-caption text-text-2">{m.admin_cfg_sandbox_test_hint()}</p>
		{/if}

		{#if feedback}
			<Notice
				kind={feedback.ok ? 'success' : 'error'}
				text={feedback.ok ? m.admin_config_saved() : m.admin_config_save_failed()}
				detail={!feedback.ok ? feedback.detail : undefined}
			/>
		{:else if testing}
			<Notice kind="info" text={m.admin_cfg_sandbox_test_wait()} />
		{:else if testNotice}
			<Notice kind={testNotice.kind} text={testNotice.text} detail={testNotice.detail} />
		{:else if testFeedback && !testFeedback.ok}
			<Notice kind="error" text={m.admin_config_test_failed()} detail={testFeedback.detail} />
		{/if}
	</FormSection>
</form>
