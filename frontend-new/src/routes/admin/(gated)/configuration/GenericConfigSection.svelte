<script lang="ts">
	import { PlugZap } from '@lucide/svelte';
	import { enhance } from '$app/forms';
	import { m } from '$lib/paraglide/messages';
	import type { ConfigField, ConfigSection } from '$lib/admin/api';
	import { TESTABLE, fieldLabel, sectionLabel } from '$lib/admin/configuration';
	import FormSection from '$lib/ds/admin/FormSection.svelte';
	import Notice from '$lib/ds/admin/Notice.svelte';
	import SecretField from '$lib/ds/admin/SecretField.svelte';
	import Select from '$lib/ds/admin/Select.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import TextField from '$lib/ds/inputs/TextField.svelte';

	type SaveFeedback = { ok: true } | { ok: false; detail?: string } | null;
	type TestFeedback = { ok: true; success: boolean; message: string } | { ok: false; detail?: string } | null;

	type Props = {
		section: ConfigSection;
		/** One card of a section that has several: its name and its own words. */
		part?: { name: string; title: string; description: string };
		canManage: boolean;
		feedback: SaveFeedback;
		testFeedback: TestFeedback;
	};
	let { section, part, canManage, feedback, testFeedback }: Props = $props();

	const label = $derived(part ?? sectionLabel(section.name));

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

{#snippet actions()}
	{#if TESTABLE.includes(section.name)}
		<Button
			label={m.admin_config_test()}
			variant="secondary"
			iconStart={PlugZap}
			onclick={(event) => {
				const owner = (event.currentTarget as HTMLElement).closest('form');
				owner?.requestSubmit(owner.querySelector<HTMLButtonElement>('button[data-test]'));
			}}
		/>
	{/if}
	<Button label={m.admin_save()} variant="inverse" type="submit" />
{/snippet}

<form method="POST" action="?/save" use:enhance={() => ({ update }) => update({ reset: false })}>
	<input type="hidden" name="section" value={section.name} />
	{#if part}<input type="hidden" name="part" value={part.name} />{/if}
	<button type="submit" formaction="?/test" data-test hidden tabindex="-1" aria-hidden="true"></button>
	<FormSection title={label.title} description={label.description} footer={canManage ? actions : undefined}>
		<div class="grid gap-4 sm:grid-cols-2">
			{#each section.fields as field (field.name)}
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
			{/each}
		</div>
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
			{:else}
				<Notice kind="error" text={m.admin_config_test_failed()} detail={testFeedback.detail} />
			{/if}
		{/if}
	</FormSection>
</form>
