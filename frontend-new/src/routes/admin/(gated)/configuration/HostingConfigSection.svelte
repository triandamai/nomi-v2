<script lang="ts">
	import { PlugZap } from '@lucide/svelte';
	import { enhance } from '$app/forms';
	import { m } from '$lib/paraglide/messages';
	import type { ConfigField, ConfigSection, HostingCheck, HostingCheckPart } from '$lib/admin/api';
	import {
		fieldLabel,
		HOSTING_PROVIDERS,
		hostingProviderLabel,
		isHostingProvider,
		partitionHostingFields,
		sectionLabel,
		type HostingProvider,
	} from '$lib/admin/configuration';
	import FormSection from '$lib/ds/admin/FormSection.svelte';
	import Notice from '$lib/ds/admin/Notice.svelte';
	import SecretField from '$lib/ds/admin/SecretField.svelte';
	import Select from '$lib/ds/admin/Select.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Segmented from '$lib/ds/inputs/Segmented.svelte';
	import Tabs from '$lib/ds/inputs/Tabs.svelte';
	import TextField from '$lib/ds/inputs/TextField.svelte';
	import Status from '$lib/ds/status/Status.svelte';
	import GoogleSetup from './GoogleSetup.svelte';
	import Tag from '$lib/ds/status/Tag.svelte';

	type SaveFeedback = { ok: true } | { ok: false; detail?: string } | null;
	type TestFeedback = { ok: true; success: boolean; message: string; checks?: HostingCheck[] } | { ok: false; detail?: string } | null;

	type Props = {
		section: ConfigSection;
		canManage: boolean;
		feedback: SaveFeedback;
		testFeedback: TestFeedback;
	};
	let { section, canManage, feedback, testFeedback }: Props = $props();

	const label = $derived(sectionLabel(section.name));
	const partitioned = $derived(partitionHostingFields(section.fields));

	const initialProvider = (): HostingProvider => {
		const raw = section.fields.find((field) => field.name === 'provider')?.value;
		return isHostingProvider(raw) ? raw : 'shipyard';
	};

	const savedProvider = $derived<HostingProvider>(
		isHostingProvider(section.fields.find((field) => field.name === 'provider')?.value)
			? (section.fields.find((field) => field.name === 'provider')?.value as HostingProvider)
			: 'shipyard',
	);

	let activeProvider = $state<HostingProvider>(initialProvider());
	let selectedProvider = $state<HostingProvider>(initialProvider());

	const providerOptions = $derived(
		HOSTING_PROVIDERS.map((id) => ({
			value: id,
			label: hostingProviderLabel(id),
		})),
	);

	function selectActiveProvider(next: string) {
		if (!isHostingProvider(next)) return;
		activeProvider = next;
		selectedProvider = next;
	}

	const CHECK_LABELS: Record<HostingCheckPart, () => string> = {
		run: m.admin_cfg_check_run,
		build: m.admin_cfg_check_build,
		registry: m.admin_cfg_check_registry,
		database: m.admin_cfg_check_database,
		relay: m.admin_cfg_check_relay,
		address: m.admin_cfg_check_address,
	};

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
		<SecretField
			label={fieldLabel(section.name, field.name)}
			name="value_{field.name}"
			set={field.set}
			status={secretStatus(field)}
			disabled={!canManage}
		/>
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

{#snippet actions()}
	<Button
		label={m.admin_config_test()}
		variant="secondary"
		iconStart={PlugZap}
		onclick={(event) => {
			const owner = (event.currentTarget as HTMLElement).closest('form');
			owner?.requestSubmit(owner.querySelector<HTMLButtonElement>('button[data-test]'));
		}}
	/>
	<Button label={m.admin_save()} variant="inverse" type="submit" />
{/snippet}

<form method="POST" action="?/save" use:enhance={() => ({ update }) => update({ reset: false })}>
	<input type="hidden" name="section" value={section.name} />
	<input type="hidden" name="value_provider" value={activeProvider} />
	<button type="submit" formaction="?/test" data-test hidden tabindex="-1" aria-hidden="true"></button>

	<FormSection title={label.title} description={label.description} footer={canManage ? actions : undefined}>
		{#snippet aside()}
			<Status kind="live" label={hostingProviderLabel(savedProvider)} />
		{/snippet}

		<div class="flex flex-wrap items-center justify-between gap-3 rounded-sm border border-border bg-surface p-3.5">
			<span class={['text-ui font-medium text-text', canManage && 'max-sm:hidden']}>{m.admin_cfg_hosting_active_provider()}</span>
			{#if canManage}
				<div class="w-full sm:hidden">
					<Select label={m.admin_cfg_hosting_active_provider()} options={providerOptions} value={activeProvider} onchange={selectActiveProvider} />
				</div>
				<div class="max-w-full overflow-x-auto max-sm:hidden">
					<Segmented
						label={m.admin_cfg_hosting_active_provider()}
						options={providerOptions}
						value={activeProvider}
						surface="bg"
						onchange={selectActiveProvider}
					/>
				</div>
			{:else}
				<Tag kind="neutral" label={hostingProviderLabel(activeProvider)} />
			{/if}
		</div>

		<div class="flex flex-col gap-4">
			<Tabs label={m.admin_cfg_hosting_provider_config()} tabs={providerOptions} bind:value={selectedProvider} />

			{#each HOSTING_PROVIDERS as id (id)}
				<div class:hidden={selectedProvider !== id} class="flex flex-col gap-4">
					{#if id === 'shipyard'}
						<Notice kind="info" text={m.admin_cfg_hosting_shipyard_note()} />
					{:else}
						<div class="grid gap-4 sm:grid-cols-2">
							{#each partitioned.byProvider[id] as field (field.name)}
								{@render fieldControl(field)}
							{/each}
						</div>
					{/if}
				</div>
			{/each}
		</div>

		{#if partitioned.extra.length > 0}
			<div class="grid gap-4 border-t border-border pt-4 sm:grid-cols-2">
				{#each partitioned.extra as field (field.name)}
					{@render fieldControl(field)}
				{/each}
			</div>
		{/if}

		{#if feedback}
			<Notice
				kind={feedback.ok ? 'success' : 'error'}
				text={feedback.ok ? m.admin_config_saved() : m.admin_config_save_failed()}
				detail={!feedback.ok ? feedback.detail : undefined}
			/>
		{:else if testFeedback}
			{#if testFeedback.ok}
				<Notice
					kind={testFeedback.success ? 'success' : 'error'}
					text={testFeedback.success ? m.admin_config_test_ok() : m.admin_config_test_failed()}
					detail={testFeedback.message || undefined}
				/>
				{#if testFeedback.checks?.length}
					<ul aria-label={m.admin_cfg_checks()} class="flex flex-col divide-y divide-border rounded-sm border border-border">
						{#each testFeedback.checks as check (check.part)}
							<li class="flex flex-col gap-1 p-3 sm:flex-row sm:gap-4">
								<div class="flex shrink-0 items-center justify-between gap-3 sm:w-52 sm:self-start">
									<span class="text-ui font-medium text-text">{CHECK_LABELS[check.part]()}</span>
									<Status kind={check.ok ? 'live' : 'failed'} label={check.ok ? m.admin_cfg_check_ready() : m.admin_cfg_check_missing()} small />
								</div>
								<p class="min-w-0 flex-1 text-caption text-pretty break-words text-text-2">{check.message}</p>
							</li>
						{/each}
					</ul>
				{/if}
			{:else}
				<Notice kind="error" text={m.admin_config_test_failed()} detail={testFeedback.detail} />
			{/if}
		{/if}
	</FormSection>
</form>

{#if selectedProvider === 'cloud_run'}
	<div class="mt-6"><GoogleSetup {canManage} /></div>
{/if}
