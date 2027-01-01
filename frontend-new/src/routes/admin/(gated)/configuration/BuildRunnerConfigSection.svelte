<script lang="ts">
	import { Server } from '@lucide/svelte';
	import { enhance } from '$app/forms';
	import { m } from '$lib/paraglide/messages';
	import type { ConfigField, ConfigSection, ShipyardBuilderStatus } from '$lib/admin/api';
	import {
		BUILD_RUNNER_KINDS,
		buildRunnerEnabled,
		buildRunnerLabel,
		computeBuildRunnerOrder,
		fieldLabel,
		isBuildRunnerKind,
		sectionLabel,
		type BuildRunnerKind,
	} from '$lib/admin/configuration';
	import FormSection from '$lib/ds/admin/FormSection.svelte';
	import Notice from '$lib/ds/admin/Notice.svelte';
	import SecretField from '$lib/ds/admin/SecretField.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Segmented from '$lib/ds/inputs/Segmented.svelte';
	import TextField from '$lib/ds/inputs/TextField.svelte';
	import Toggle from '$lib/ds/inputs/Toggle.svelte';
	import Status from '$lib/ds/status/Status.svelte';
	import Tag from '$lib/ds/status/Tag.svelte';

	type Feedback = { ok: true; detail?: string } | { ok: false; detail?: string } | null;

	type Props = {
		section: ConfigSection;
		canManage: boolean;
		shipyardBuilder: ShipyardBuilderStatus | null;
		feedback: Feedback;
		provisionFeedback: Feedback;
	};
	let { section, canManage, shipyardBuilder, feedback, provisionFeedback }: Props = $props();

	const label = $derived(sectionLabel(section.name));
	const fieldsByName = $derived(new Map(section.fields.map((f) => [f.name, f])));

	const readInitialPrimary = (): BuildRunnerKind => {
		const raw = section.fields.find((f) => f.name === 'primary')?.value;
		return isBuildRunnerKind(raw) ? raw : 'boat';
	};
	const readInitialEnabled = (): Record<BuildRunnerKind, boolean> => {
		const map = new Map(section.fields.map((f) => [f.name, f]));
		return {
			boat: buildRunnerEnabled(map, 'boat'),
			fly: buildRunnerEnabled(map, 'fly'),
			shipyard: buildRunnerEnabled(map, 'shipyard'),
			cloud_build: buildRunnerEnabled(map, 'cloud_build'),
		};
	};

	let primaryRunner = $state<BuildRunnerKind>(readInitialPrimary());
	let runnerEnabled = $state<Record<BuildRunnerKind, boolean>>(readInitialEnabled());
	let provisioning = $state(false);

	const availableRunners = $derived.by(() => {
		const supported = BUILD_RUNNER_KINDS.filter((id) => fieldsByName.has(`${id}_enabled`));
		return supported.length > 0 ? supported : [...BUILD_RUNNER_KINDS];
	});

	const activeChain = $derived(
		computeBuildRunnerOrder(primaryRunner, runnerEnabled).filter((id) => availableRunners.includes(id)),
	);
	const chainSummary = $derived(
		activeChain.length > 0 ? activeChain.map((k) => buildRunnerLabel(k)).join(' → ') : m.admin_cfg_build_runner_none_enabled(),
	);

	const primaryOptions = $derived(
		availableRunners.map((id) => ({
			value: id,
			label: buildRunnerLabel(id),
		})),
	);

	const extraFields = $derived(
		section.fields.filter(
			(f) => f.name !== 'primary' && !BUILD_RUNNER_KINDS.some((kind) => f.name === `${kind}_enabled`),
		),
	);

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

{#snippet footer()}
	<Button label={m.admin_save()} variant="inverse" type="submit" />
{/snippet}

<form method="POST" action="?/save" use:enhance={() => ({ update }) => update({ reset: false })}>
	<input type="hidden" name="section" value={section.name} />
	<input type="hidden" name="value_primary" value={primaryRunner} />
	{#each availableRunners as kind (kind)}
		<input type="hidden" name="value_{kind}_enabled" value={runnerEnabled[kind] ? 'on' : 'off'} />
	{/each}

	<FormSection title={label.title} description={label.description} footer={canManage ? footer : undefined}>
		{#snippet aside()}
			<Status
				kind={activeChain.length > 0 ? 'live' : 'idle'}
				label={chainSummary}
			/>
		{/snippet}

		<div class="flex flex-col gap-4 rounded-sm border border-border bg-surface p-3.5">
			<div class="flex flex-wrap items-center justify-between gap-3">
				<span class="text-ui font-medium text-text">{fieldLabel(section.name, 'primary')}</span>
				{#if canManage}
					<div class="max-w-full overflow-x-auto">
						<Segmented
							label={fieldLabel(section.name, 'primary')}
							options={primaryOptions}
							value={primaryRunner}
							surface="bg"
							onchange={(next) => {
								if (!isBuildRunnerKind(next)) return;
								primaryRunner = next;
								runnerEnabled[next] = true;
							}}
						/>
					</div>
				{:else}
					<Tag kind="neutral" label={buildRunnerLabel(primaryRunner)} />
				{/if}
			</div>

			<div class="grid gap-3 border-t border-border pt-3 sm:grid-cols-2">
				{#each availableRunners as kind (kind)}
					<div class="flex items-center justify-between gap-2 rounded-sm border border-border bg-bg px-3 py-2">
						<span class="text-ui text-text">{buildRunnerLabel(kind)}</span>
						<Toggle
							label={fieldLabel(section.name, `${kind}_enabled`)}
							bind:checked={runnerEnabled[kind]}
							disabled={!canManage}
						/>
					</div>
				{/each}
			</div>

			<div class="flex flex-wrap items-center gap-2 text-caption text-text-2">
				<span class="font-medium">{m.admin_cfg_build_runner_chain_label()}:</span>
				<span class="font-mono text-text">{chainSummary}</span>
			</div>
		</div>

		<div class="grid gap-4 sm:grid-cols-2">
			{#each extraFields as field (field.name)}
				{#if field.kind === 'secret'}
					<SecretField
						label={fieldLabel(section.name, field.name)}
						name="value_{field.name}"
						set={field.set}
						status={secretStatus(field)}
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
			{/each}
		</div>

		{#if feedback}
			<Notice
				kind={feedback.ok ? 'success' : 'error'}
				text={feedback.ok ? m.admin_config_saved() : m.admin_config_save_failed()}
				detail={!feedback.ok ? feedback.detail : undefined}
			/>
		{/if}

		{#if shipyardBuilder}
			<div class="flex flex-col gap-3 border-t border-border pt-4">
				<div class="flex flex-col gap-3 rounded-sm border border-border bg-surface p-3.5 sm:flex-row sm:items-start sm:justify-between">
					<div class="flex min-w-0 flex-1 flex-col gap-1">
						<div class="flex flex-wrap items-center gap-2">
							<span class="text-ui font-medium text-text">{m.admin_cfg_build_runner_shipyard_title()}</span>
							<Status
								kind={shipyardBuilder.configured ? 'live' : 'idle'}
								label={shipyardBuilder.configured
									? m.admin_cfg_build_runner_shipyard_ready()
									: m.admin_cfg_build_runner_shipyard_unconfigured()}
							/>
						</div>
						<p class="text-caption text-text-2">{m.admin_cfg_build_runner_shipyard_desc()}</p>
						{#if shipyardBuilder.url}
							<p class="font-mono text-caption text-text">{shipyardBuilder.url}</p>
						{:else if !shipyardBuilder.shipyard_available && !fieldsByName.get('shipyard_builder_url')?.set}
							<p class="text-caption text-text-2">{m.admin_cfg_build_runner_shipyard_needs_shipyard()}</p>
						{/if}
					</div>

					{#if canManage && shipyardBuilder.shipyard_available}
						<Button
							label={shipyardBuilder.configured
								? m.admin_cfg_build_runner_shipyard_reprovision()
								: m.admin_cfg_build_runner_shipyard_provision()}
							variant="secondary"
							iconStart={Server}
							disabled={provisioning}
							onclick={(event) => {
								const root = (event.currentTarget as HTMLElement).closest('form')?.nextElementSibling;
								if (root instanceof HTMLFormElement) root.requestSubmit();
							}}
						/>
					{/if}
				</div>

				{#if provisionFeedback}
					<Notice
						kind={provisionFeedback.ok ? 'success' : 'error'}
						text={provisionFeedback.ok
							? m.admin_cfg_build_runner_shipyard_provisioned()
							: m.admin_cfg_build_runner_shipyard_failed()}
						detail={!provisionFeedback.ok ? provisionFeedback.detail : undefined}
					/>
				{/if}
			</div>
		{/if}
	</FormSection>
</form>

{#if canManage && shipyardBuilder?.shipyard_available}
	<form
		method="POST"
		action="?/provisionShipyardBuilder"
		hidden
		use:enhance={() => {
			provisioning = true;
			return async ({ update }) => {
				await update({ reset: false });
				provisioning = false;
			};
		}}
	></form>
{/if}
