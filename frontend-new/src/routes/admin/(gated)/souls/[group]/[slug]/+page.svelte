<script lang="ts">
	import { enhance } from '$app/forms';
	import { m } from '$lib/paraglide/messages';
	import { can } from '$lib/admin/access';
	import PageHeader from '$lib/ds/admin/PageHeader.svelte';
	import FormSection from '$lib/ds/admin/FormSection.svelte';
	import TextArea from '$lib/ds/admin/TextArea.svelte';
	import Tag from '$lib/ds/status/Tag.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';
	import Outcome from '$lib/admin/ui/Outcome.svelte';

	let { data, form } = $props();

	const canWrite = $derived(can(data.access, 'agents', 'write'));
	const soul = $derived(data.soul.ok ? data.soul.data : null);
</script>

{#snippet editorFooter()}
	<div class="flex flex-wrap items-center gap-2">
		<Button label={m.admin_save()} variant="inverse" type="submit" />
	</div>
{/snippet}

{#snippet headerActions()}
	{#if canWrite && soul}
		<form method="POST" action="?/reset" use:enhance>
			<Button label={m.admin_souls_reset()} variant="ghost" type="submit" />
		</form>
	{/if}
{/snippet}

{#if !data.soul.ok}
	<PageHeader title={m.admin_page_souls()} back={{ href: '/admin/souls', label: m.admin_souls_back() }} />
	<LoadFailed title={m.admin_souls_failed()} problem={data.soul.problem} />
{:else if soul}
	<PageHeader
		title={soul.name}
		intro={soul.description}
		meta="{soul.id}.md"
		back={{ href: '/admin/souls', label: m.admin_souls_back() }}
		actions={canWrite ? headerActions : undefined}
	/>

	<div class="flex flex-wrap items-center gap-2">
		<Tag kind={soul.customized ? 'go' : 'neutral'} label={soul.customized ? m.admin_souls_customized() : m.admin_souls_default()} />
		<Tag kind="neutral" label={soul.source} />
		{#if soul.current_version > 0}
			<Tag kind="neutral" label="v{soul.current_version}" />
		{/if}
		{#if soul.remixable}
			<Tag kind="go" label={m.admin_souls_remixable()} />
		{/if}
	</div>

	<Outcome {form} action="save" done={m.admin_souls_saved()} failed={m.admin_souls_save_failed()} />
	<Outcome {form} action="reset" done={m.admin_souls_reset_done()} failed={m.admin_souls_reset_failed()} />
	<Outcome {form} action="rollback" done={m.admin_souls_restored()} failed={m.admin_souls_restore_failed()} />

	<div class="flex flex-col gap-6">
		<form method="POST" action="?/save" use:enhance={() => ({ update }) => update({ reset: false })}>
			<FormSection
				title={m.admin_souls_editor_title()}
				description={m.admin_souls_editor_desc()}
				footer={canWrite ? editorFooter : undefined}
			>
				{#if soul.variables.length > 0}
					<div class="flex flex-wrap items-center gap-2">
						<span class="text-caption font-medium text-text-2">{m.admin_souls_variables_label()}:</span>
						{#each soul.variables as variable (variable)}
							<span class="rounded-xs border border-border-strong bg-surface-2 px-1.5 py-0.5 font-mono text-label text-text">{`{${variable}}`}</span>
						{/each}
					</div>
				{/if}

				<TextArea
					label={m.admin_souls_markdown_label()}
					name="raw_markdown"
					value={soul.raw_markdown}
					helper={m.admin_souls_markdown_helper()}
					rows={22}
					mono
					required
					disabled={!canWrite}
				/>

				<details class="rounded-sm border border-border bg-surface-2 p-3">
					<summary class="cursor-pointer text-caption font-medium text-text-2">{m.admin_souls_default_seed()}</summary>
					<pre class="mt-3 overflow-x-auto whitespace-pre-wrap font-mono text-label text-text-2">{soul.default_markdown}</pre>
				</details>
			</FormSection>
		</form>

		<FormSection title={m.admin_souls_history_title()} description={m.admin_souls_history_desc()}>
			{#if soul.versions.length === 0}
				<p class="text-caption text-text-3">{m.admin_souls_history_empty()}</p>
			{:else}
				<div class="flex flex-col divide-y divide-border">
					{#each soul.versions as entry (entry.version)}
						<div class="flex flex-wrap items-center justify-between gap-3 py-2.5">
							<div class="flex flex-wrap items-center gap-2">
								<span class="font-mono text-label font-medium text-text">v{entry.version}</span>
								<span class="text-caption text-text-3">{new Date(entry.created_at).toLocaleString()}</span>
							</div>
							{#if canWrite && entry.version !== soul.current_version}
								<form method="POST" action="?/rollback" use:enhance>
									<input type="hidden" name="version" value={entry.version} />
									<Button label={m.admin_souls_restore()} variant="ghost" type="submit" />
								</form>
							{/if}
						</div>
					{/each}
				</div>
			{/if}
		</FormSection>
	</div>
{/if}
