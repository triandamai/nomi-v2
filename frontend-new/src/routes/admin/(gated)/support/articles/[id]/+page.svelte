<script lang="ts">
	import { enhance } from '$app/forms';
	import { m } from '$lib/paraglide/messages';
	import { can } from '$lib/admin/access';
	import PageHeader from '$lib/ds/admin/PageHeader.svelte';
	import FormSection from '$lib/ds/admin/FormSection.svelte';
	import TextArea from '$lib/ds/admin/TextArea.svelte';
	import ConfirmDialog from '$lib/ds/admin/ConfirmDialog.svelte';
	import TextField from '$lib/ds/inputs/TextField.svelte';
	import Segmented from '$lib/ds/inputs/Segmented.svelte';
	import Toggle from '$lib/ds/inputs/Toggle.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';
	import Outcome from '$lib/admin/ui/Outcome.svelte';

	// Support → an article (support: write; view shows it; deleting needs manage): its title, its
	// answer, tags, and whether the help desk answers from it.
	let { data, form } = $props();

	const canWrite = $derived(can(data.access, 'support', 'write'));
	const canManage = $derived(can(data.access, 'support', 'manage'));
	const existing = $derived(data.article?.ok ? data.article.data : null);
	const initial = () => (data.article?.ok ? data.article.data.published : true);
	let published = $state(initial());
	const shown = () => (data.article?.ok ? data.article.data : null);
	let inDocs = $state(shown()?.in_docs ?? false);
	let language = $state<string>(shown()?.language ?? 'en');
	let deleting = $state(false);
	let deleteForm: HTMLFormElement | undefined = $state();
</script>

{#snippet save()}<Button label={existing ? m.admin_save() : m.admin_article_create()} variant="inverse" type="submit" />{/snippet}

{#if data.article && !data.article.ok}
	<PageHeader title={m.admin_page_support()} back={{ href: '/admin/support', label: m.admin_article_back() }} />
	<LoadFailed title={m.admin_article_failed()} problem={data.article.problem} />
{:else}
	<PageHeader title={existing?.title ?? m.admin_article_new()} back={{ href: '/admin/support', label: m.admin_article_back() }} />
	<form method="POST" action="?/save" use:enhance={() => ({ update }) => update({ reset: false })}>
		<FormSection title={m.admin_article_section()} description={m.admin_article_section_desc()} footer={canWrite ? save : undefined}>
			<div class="flex flex-col gap-4">
				<TextField label={m.admin_draft_title()} name="title" value={existing?.title ?? ''} required disabled={!canWrite} autocomplete="off" />
				<TextArea rows={14} label={m.admin_draft_body()} name="body" value={existing?.body ?? ''} disabled={!canWrite} />
				<TextField label={m.admin_draft_tags()} name="tags" value={existing?.tags.join(', ') ?? ''} helper={m.admin_draft_tags_helper()} disabled={!canWrite} autocomplete="off" />
				<div class="flex items-center justify-between gap-4 text-ui text-text"><span aria-hidden="true">{m.admin_article_publish()}</span><Toggle label={m.admin_article_publish()} bind:checked={published} disabled={!canWrite} /></div>
				<input type="hidden" name="published" value={published ? 'on' : ''} />
				<div class="flex items-center justify-between gap-4 text-ui text-text"><span aria-hidden="true">{m.admin_article_docs()}</span><Toggle label={m.admin_article_docs()} bind:checked={inDocs} disabled={!canWrite} /></div>
				<input type="hidden" name="in_docs" value={inDocs ? 'on' : ''} />
				<input type="hidden" name="language" value={language} />
				{#if inDocs}
					<Segmented label={m.admin_article_language()} bind:value={language} options={[{ value: 'en', label: 'English' }, { value: 'id', label: 'Indonesia' }]} />
					<TextField label={m.admin_article_section_name()} name="section" value={existing?.section ?? ''} helper={m.admin_article_section_name_help()} disabled={!canWrite} autocomplete="off" />
					<TextField label={m.admin_article_slug()} name="slug" value={existing?.slug ?? ''} helper={m.admin_article_slug_help()} disabled={!canWrite} autocomplete="off" />
				{:else}
					<input type="hidden" name="section" value={existing?.section ?? ''} />
					<input type="hidden" name="slug" value={existing?.slug ?? ''} />
				{/if}
			</div>
			<Outcome {form} action="save" done={m.admin_article_saved()} failed={m.admin_article_save_failed()} />
		</FormSection>
	</form>

	{#if existing && canManage}
		{#snippet remove()}<Button label={m.admin_article_delete()} variant="danger" onclick={() => (deleting = true)} />{/snippet}
		<FormSection title={m.admin_article_delete_section()} description={m.admin_article_delete_desc()} footer={remove} danger>
			<Outcome {form} action="delete" failed={m.admin_article_delete_failed()} />
		</FormSection>
		<form bind:this={deleteForm} method="POST" action="?/delete" use:enhance hidden></form>
		<ConfirmDialog
			bind:open={deleting}
			title={m.admin_article_delete_title({ title: existing.title })}
			body={m.admin_article_delete_body()}
			confirmLabel={m.admin_article_delete()}
			cancelLabel={m.admin_cancel()}
			onconfirm={() => {
				deleting = false;
				deleteForm?.requestSubmit();
			}}
		/>
	{/if}
{/if}
