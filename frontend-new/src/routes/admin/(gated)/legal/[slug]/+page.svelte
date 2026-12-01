<script lang="ts">
	import { enhance } from '$app/forms';
	import { ArrowUpRight, Eye, PenLine, Plus } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { can } from '$lib/admin/access';
	import { nextVersion, type LegalText, type LegalVersion } from '$lib/admin/legal';
	import PageHeader from '$lib/ds/admin/PageHeader.svelte';
	import FormSection from '$lib/ds/admin/FormSection.svelte';
	import TextArea from '$lib/ds/admin/TextArea.svelte';
	import Notice from '$lib/ds/admin/Notice.svelte';
	import ConfirmDialog from '$lib/ds/admin/ConfirmDialog.svelte';
	import Dialog from '$lib/ds/overlays/Dialog.svelte';
	import Tabs from '$lib/ds/inputs/Tabs.svelte';
	import TextField from '$lib/ds/inputs/TextField.svelte';
	import Checkbox from '$lib/ds/inputs/Checkbox.svelte';
	import Tag from '$lib/ds/status/Tag.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Prose from '$lib/ds/thread/Prose.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';
	import Outcome from '$lib/admin/ui/Outcome.svelte';

	// Admin › Legal › a document (legal: view; write for drafts and the document's settings; manage
	// to publish and withdraw). Its versions down the side; the one shown is edited while it's a
	// draft, in Indonesian (binding) and English, with a preview as the public page renders it. A
	// published version is read only: a change starts a new version copied from it. Built directly
	// from the console's components (no pen frames, the owner's call for admin).
	let { data, form } = $props();

	const language = getLocale();
	const canWrite = $derived(can(data.access, 'legal', 'write'));
	const canManage = $derived(can(data.access, 'legal', 'manage'));
	const doc = $derived(data.document.ok ? data.document.data : null);
	const shown = $derived<LegalVersion | null>(doc?.versions.find((v) => v.version === data.selected) ?? null);
	const editable = $derived(Boolean(shown && shown.status === 'draft' && canWrite));
	const current = $derived(doc?.versions.find((v) => v.status === 'published') ?? null);

	const empty: LegalText = { title: '', summary: '', body_md: '' };
	let lang = $state('id');
	let bodies = $state({ id: '', en: '' });
	let previewing = $state(false);
	let previewHtml = $state('');
	let creating = $state(false);
	let newMaterial = $state(false);
	let publishing = $state(false);
	let reviewed = $state(false);
	let deleting = $state(false);
	let withdrawing = $state(false);
	let deleteForm: HTMLFormElement | undefined = $state();
	let withdrawForm: HTMLFormElement | undefined = $state();

	$effect(() => {
		bodies = { id: shown?.texts.id.body_md ?? '', en: shown?.texts.en?.body_md ?? '' };
		previewing = false;
	});

	const newVersion = $derived(nextVersion(doc?.versions.map((v) => v.version) ?? [], newMaterial));
	const date = (iso: string | null) => (iso ? new Date(iso).toLocaleDateString(language, { day: 'numeric', month: 'short', year: 'numeric' }) : '—');
	const text = (which: 'id' | 'en') => (which === 'id' ? shown?.texts.id : shown?.texts.en) ?? empty;

	async function preview() {
		previewing = !previewing;
		if (!previewing) return;
		const response = await fetch('/admin/legal/preview', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ markdown: lang === 'en' ? bodies.en : bodies.id }) });
		previewHtml = response.ok ? ((await response.json()) as { html: string }).html : '';
	}
</script>

{#if !doc}
	<PageHeader title={m.admin_page_legal()} back={{ href: '/admin/legal', label: m.admin_legal_back() }} />
	{#if !data.document.ok}<LoadFailed title={m.admin_legal_load_failed()} problem={data.document.problem} />{/if}
{:else}
	<PageHeader
		title={shown?.texts.id.title ?? doc.slug}
		meta={current ? m.admin_legal_meta_public({ slug: doc.slug, version: current.version, date: date(current.published_at) }) : m.admin_legal_meta_draft({ slug: doc.slug })}
		back={{ href: '/admin/legal', label: m.admin_legal_back() }}
	>
		{#snippet actions()}
			{#if current && !doc.deleted}<Button label={m.admin_legal_view_public()} variant="secondary" iconEnd={ArrowUpRight} href="/legal/{doc.slug}" external />{/if}
			{#if canWrite}<Button label={m.admin_legal_new_version()} variant="secondary" iconStart={Plus} onclick={() => (creating = true)} />{/if}
		{/snippet}
	</PageHeader>

	{#if doc.deleted}<Notice kind="warning" text={m.admin_legal_withdrawn_notice()} />{/if}
	<Outcome {form} action={['publish', 'newVersion', 'deleteVersion', 'withdraw']} done={m.admin_legal_published()} failed={m.admin_legal_action_failed()} />

	<div class="flex w-full flex-col gap-6 lg:flex-row lg:items-start">
		<nav aria-label={m.admin_legal_versions()} class="flex w-full shrink-0 flex-col gap-0.5 lg:w-55">
			<p class="px-2.5 pb-1.5 font-mono text-label tracking-label text-text-3 uppercase">{m.admin_legal_versions()}</p>
			{#each doc.versions as version (version.version)}
				<a
					href="?v={version.version}"
					aria-current={version.version === shown?.version ? 'page' : undefined}
					class={['flex items-center gap-2 rounded-sm px-2.5 py-2 outline-offset-1', version.version === shown?.version ? 'bg-surface-2 text-text' : 'text-text-2 hover:bg-surface-2']}
				>
					<span class="font-mono text-label">v{version.version}</span>
					<span class="flex-1"></span>
					<Tag kind={version.status === 'draft' ? 'no-go' : version.material ? 'go' : 'neutral'} label={version.status === 'draft' ? m.admin_legal_status_draft() : version.material ? m.admin_legal_status_material() : m.admin_legal_status_published()} />
				</a>
			{:else}
				<p class="px-2.5 text-caption text-text-3">{m.admin_legal_no_versions()}</p>
			{/each}
			<p class="px-2.5 pt-2 text-caption text-text-3">{m.admin_legal_versions_note()}</p>
		</nav>

		<div class="flex min-w-0 flex-1 flex-col gap-6">
			{#if shown}
				{#key shown.version}
					<form method="POST" action="?/saveVersion" use:enhance={() => ({ update }) => update({ reset: false })}>
						<input type="hidden" name="version" value={shown.version} />
						{#snippet footer()}
							{#if editable}
								<Button label={m.admin_legal_delete_draft()} variant="ghost-danger" onclick={() => (deleting = true)} />
								<span class="flex-1"></span>
								<Button label={m.admin_legal_save_draft()} variant="secondary" type="submit" />
								{#if canManage}<Button label={m.admin_legal_publish_button({ version: shown.version })} variant="inverse" onclick={() => (publishing = true)} />{/if}
							{/if}
						{/snippet}
						<FormSection
							title={m.admin_legal_version_title({ version: shown.version })}
							description={shown.status === 'draft' ? m.admin_legal_draft_desc() : m.admin_legal_published_desc({ date: date(shown.published_at) })}
							footer={editable ? footer : undefined}
						>
							<div class="flex flex-col gap-4">
								{#if shown.status === 'published'}<Notice kind="info" text={m.admin_legal_published_readonly()} />{/if}
								<div class="grid gap-4 sm:grid-cols-2">
									<TextField label={m.admin_legal_effective()} name="effective_at" value={shown.effective_at ?? ''} placeholder="2027-03-01" helper={m.admin_legal_effective_helper()} mono disabled={!editable} autocomplete="off" />
									<div class="flex flex-col gap-1 pt-6">
										<Checkbox label={m.admin_legal_material()} name="material" checked={shown.material} disabled={!editable} />
										<p class="text-caption text-text-3">{m.admin_legal_material_helper()}</p>
									</div>
								</div>
								<div class="flex items-end justify-between gap-3">
									<Tabs label={m.admin_legal_language()} tabs={[{ value: 'id', label: m.admin_legal_lang_id() }, { value: 'en', label: m.admin_legal_lang_en() }]} bind:value={lang} onchange={() => (previewing = false)} />
									<Button label={previewing ? m.admin_legal_write() : m.admin_legal_preview()} variant="ghost" iconStart={previewing ? PenLine : Eye} onclick={preview} />
								</div>
								{#each ['id', 'en'] as const as which (which)}
									<div class="flex flex-col gap-4" hidden={lang !== which}>
										<TextField label={m.admin_legal_field_title()} name="{which}_title" value={text(which).title} required={which === 'id'} disabled={!editable} autocomplete="off" />
										<TextField label={m.admin_legal_field_summary()} name="{which}_summary" value={text(which).summary} disabled={!editable} autocomplete="off" />
										<div hidden={previewing}>
											<TextArea label={m.admin_legal_field_body()} name="{which}_body" value={text(which).body_md} rows={22} mono disabled={!editable} helper={m.admin_legal_body_helper({ count: String((which === 'id' ? bodies.id : bodies.en).length) })} oninput={(value) => (bodies[which] = value)} />
										</div>
									</div>
								{/each}
								{#if previewing}
									<div class="max-h-150 overflow-y-auto rounded-sm p-4 outline -outline-offset-1 outline-border"><Prose html={previewHtml} /></div>
								{/if}
								<Outcome {form} action="saveVersion" done={m.admin_legal_saved()} failed={m.admin_legal_save_failed()} />
							</div>
						</FormSection>
					</form>
				{/key}
			{:else}
				<Notice kind="info" text={m.admin_legal_start_first()} />
			{/if}
		</div>

		<div class="flex w-full shrink-0 flex-col gap-4 lg:w-65">
			<form method="POST" action="?/saveDocument" use:enhance={() => ({ update }) => update({ reset: false })}>
				<input type="hidden" name="slug" value={doc.slug} />
				{#snippet saveDoc()}<Button label={m.admin_save()} variant="secondary" type="submit" />{/snippet}
				<FormSection title={m.admin_legal_document()} footer={canWrite ? saveDoc : undefined}>
					<div class="flex flex-col gap-4">
						<TextField label={m.admin_legal_slug()} value="/legal/{doc.slug}" helper={m.admin_legal_slug_fixed()} mono disabled />
						<TextField label={m.admin_legal_order()} name="sort" value={String(doc.sort)} mono disabled={!canWrite} autocomplete="off" />
						<TextField label={m.admin_legal_consent_key()} name="consent_key" value={doc.consent_key ?? ''} helper={m.admin_legal_consent_key_helper()} mono disabled={!canWrite} autocomplete="off" />
						<Outcome {form} action="saveDocument" done={m.admin_legal_saved()} failed={m.admin_legal_save_failed()} />
					</div>
				</FormSection>
			</form>
			{#if canManage && !doc.deleted}
				{#snippet withdraw()}<Button label={m.admin_legal_withdraw()} variant="danger" onclick={() => (withdrawing = true)} />{/snippet}
				<FormSection title={m.admin_legal_withdraw_title()} description={m.admin_legal_withdraw_desc()} footer={withdraw} danger />
			{/if}
		</div>
	</div>

	{#if canWrite}
		<Dialog bind:open={creating} title={m.admin_legal_new_version_title()} description={shown ? m.admin_legal_new_version_from({ version: shown.version }) : m.admin_legal_new_version_empty()}>
			<form method="POST" action="?/newVersion" class="flex flex-col gap-4">
				<input type="hidden" name="from" value={shown?.version ?? ''} />
				<Checkbox label={m.admin_legal_material()} name="material" bind:checked={newMaterial} />
				<TextField label={m.admin_legal_version()} name="version" value={newVersion} helper={m.admin_legal_version_helper()} mono required autocomplete="off" />
				<div class="flex justify-end gap-3">
					<Button label={m.admin_cancel()} variant="secondary" onclick={() => (creating = false)} />
					<Button label={m.admin_legal_create_version()} variant="inverse" type="submit" />
				</div>
			</form>
		</Dialog>
	{/if}

	{#if shown && editable}
		<form bind:this={deleteForm} method="POST" action="?/deleteVersion" use:enhance hidden><input type="hidden" name="version" value={shown.version} /></form>
		<ConfirmDialog
			bind:open={deleting}
			title={m.admin_legal_delete_title({ version: shown.version })}
			body={m.admin_legal_delete_body()}
			confirmLabel={m.admin_legal_delete_draft()}
			cancelLabel={m.admin_cancel()}
			onconfirm={() => {
				deleting = false;
				deleteForm?.requestSubmit();
			}}
		/>
		{#if canManage}
			<Dialog bind:open={publishing} title={m.admin_legal_publish_title({ title: shown.texts.id.title, version: shown.version })} description={m.admin_legal_publish_body()}>
				<form method="POST" action="?/publish" use:enhance={() => ({ update }) => { publishing = false; reviewed = false; return update(); }} class="flex flex-col gap-4">
					<input type="hidden" name="version" value={shown.version} />
					<dl class="flex flex-col text-ui">
						<div class="flex gap-3 border-t border-border py-2"><dt class="w-32 shrink-0 text-text-3">{m.admin_legal_effective()}</dt><dd>{shown.effective_at ?? m.admin_legal_on_publish()}</dd></div>
						<div class="flex gap-3 border-t border-border py-2"><dt class="w-32 shrink-0 text-text-3">{m.admin_legal_languages()}</dt><dd>{shown.texts.en ? m.admin_legal_both_languages() : m.admin_legal_only_id()}</dd></div>
						<div class="flex gap-3 border-y border-border py-2"><dt class="w-32 shrink-0 text-text-3">{m.admin_legal_material()}</dt><dd>{shown.material || !current ? m.admin_legal_material_yes() : m.admin_legal_material_no()}</dd></div>
					</dl>
					<Checkbox label={m.admin_legal_reviewed()} bind:checked={reviewed} />
					<div class="flex justify-end gap-3">
						<Button label={m.admin_cancel()} variant="secondary" onclick={() => (publishing = false)} />
						<Button label={m.admin_legal_publish_button({ version: shown.version })} variant="inverse" type="submit" disabled={!reviewed} />
					</div>
				</form>
			</Dialog>
		{/if}
	{/if}

	{#if canManage && !doc.deleted}
		<form bind:this={withdrawForm} method="POST" action="?/withdraw" use:enhance hidden></form>
		<ConfirmDialog
			bind:open={withdrawing}
			title={m.admin_legal_withdraw_confirm({ title: shown?.texts.id.title ?? doc.slug })}
			body={m.admin_legal_withdraw_desc()}
			confirmLabel={m.admin_legal_withdraw()}
			cancelLabel={m.admin_cancel()}
			onconfirm={() => {
				withdrawing = false;
				withdrawForm?.requestSubmit();
			}}
		/>
	{/if}
{/if}
