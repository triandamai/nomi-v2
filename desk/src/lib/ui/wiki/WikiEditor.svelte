<script lang="ts">
	import { goto } from '$app/navigation';
	import { Trash2 } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import TextField from '$ds/inputs/TextField.svelte';
	import FilterTabs from '$ds/projects/FilterTabs.svelte';
	import { BRAIN_SECTIONS } from '$lib/domain/brain';
	import { parseMarkdown } from '$lib/domain/markdown';
	import type { WikiAudience, WikiPage, WikiSpace } from '$lib/domain/types';
	import { WIKI_AUDIENCES, WIKI_SPACES, slugifyWikiTitle } from '$lib/domain/wiki';
	import Select from '$lib/ui/Select.svelte';
	import { FieldErrors, api } from '$lib/ui/client.svelte';
	import MarkdownDoc from './MarkdownDoc.svelte';

	let {
		page = null,
		onCancel,
		onSaved,
	}: {
		page?: WikiPage | null;
		onCancel: () => void;
		onSaved: (saved: WikiPage) => void;
	} = $props();

	const initial = () => page;
	let title = $state(initial()?.title ?? '');
	let slug = $state(initial()?.slug ?? '');
	let slugTouched = $state(Boolean(initial()?.slug));
	let space = $state<WikiSpace>(initial()?.space ?? 'company');
	let audience = $state<WikiAudience>(initial()?.audience ?? 'everyone');
	let brainTab = $state<string>(initial()?.brainTab ?? '');
	let summary = $state(initial()?.summary ?? '');
	let body = $state(initial()?.body ?? '# Chapter title\n\nWrite clear documentation for teammates.');
	let note = $state('');
	let mode = $state<string>('write');
	let saving = $state(false);
	let deleting = $state(false);
	let errors = $state<Record<string, string>>({});

	const MODE_OPTIONS = [
		{ value: 'write', label: 'Write' },
		{ value: 'preview', label: 'Preview' },
		{ value: 'split', label: 'Split' },
	];

	const SPACE_OPTIONS = WIKI_SPACES.map((s) => ({ value: s.id, label: s.label }));
	const AUDIENCE_OPTIONS = WIKI_AUDIENCES.map((a) => ({ value: a.id, label: a.label }));
	const BRAIN_OPTIONS = [{ value: '', label: 'None' }, ...BRAIN_SECTIONS.map((s) => ({ value: s.id, label: s.label }))];

	const previewParsed = $derived(parseMarkdown(body));

	function handleTitleInput(next: string) {
		if (!slugTouched) slug = slugifyWikiTitle(next);
	}

	async function save(e: SubmitEvent) {
		e.preventDefault();
		saving = true;
		errors = {};
		const payload = {
			title,
			slug,
			space,
			audience,
			summary,
			body,
			brainTab: brainTab || null,
			note,
		};
		try {
			const saved = page
				? await api<WikiPage>('PATCH', `/api/wiki/${page.slug}`, payload, 'Chapter saved')
				: await api<WikiPage>('POST', '/api/wiki', payload, 'Chapter published');
			onSaved(saved);
		} catch (err) {
			if (err instanceof FieldErrors) errors = err.errors;
		} finally {
			saving = false;
		}
	}

	async function remove() {
		if (!page || !confirm(`Delete "${page.title}"? This removes all its revisions.`)) return;
		deleting = true;
		try {
			await api('DELETE', `/api/wiki/${page.slug}`, undefined, 'Chapter deleted');
			await goto('/wiki');
		} finally {
			deleting = false;
		}
	}
</script>

<form onsubmit={save} class="flex flex-col gap-5 rounded-md border border-border bg-surface p-5">
	<div class="flex flex-wrap items-center justify-between gap-3 border-b border-border pb-4">
		<div>
			<h2 class="text-body font-semibold text-text">{page ? `Editing “${page.title}”` : 'Create Wiki chapter'}</h2>
			<p class="text-caption text-text-3">Every save creates a restore point and syncs with Source brain.</p>
		</div>
		<div class="max-w-full overflow-x-auto">
			<FilterTabs label="Editor view" options={MODE_OPTIONS} bind:value={mode} />
		</div>
	</div>

	<div class="grid gap-3 md:grid-cols-2">
		<TextField label="Title" bind:value={title} error={errors.title} placeholder="e.g. How customer onboarding works" oninput={handleTitleInput} required />
		<TextField
			label="URL slug"
			mono
			bind:value={slug}
			error={errors.slug}
			placeholder="customer-onboarding"
			oninput={() => (slugTouched = true)}
		/>
	</div>

	<div class="grid gap-3 md:grid-cols-3">
		<Select label="Space" bind:value={space} options={SPACE_OPTIONS} error={errors.space} />
		<Select label="Audience" bind:value={audience} options={AUDIENCE_OPTIONS} error={errors.audience} />
		<Select label="Connect to Source brain tab" bind:value={brainTab} options={BRAIN_OPTIONS} error={errors.brainTab} />
	</div>

	<TextField label="Summary" bind:value={summary} error={errors.summary} placeholder="One-sentence overview shown on Wiki home and search." />

	<div class={['grid gap-4', mode === 'split' && 'lg:grid-cols-2']}>
		{#if mode === 'write' || mode === 'split'}
			<div class="flex flex-col gap-1.5">
				<label for="wiki-body" class="text-ui font-medium text-text">Markdown content</label>
				<textarea
					id="wiki-body"
					bind:value={body}
					rows={18}
					aria-invalid={errors.body ? 'true' : undefined}
					class={[
						'w-full rounded-sm border bg-bg p-3 font-mono text-caption leading-code text-text outline-none focus:border-accent focus:shadow-focus',
						errors.body ? 'border-danger' : 'border-border-strong',
					]}
				></textarea>
				{#if errors.body}<p class="text-caption text-danger">{errors.body}</p>{/if}
			</div>
		{/if}

		{#if mode === 'preview' || mode === 'split'}
			<div class="flex flex-col gap-1.5">
				<div class="text-ui font-medium text-text">Preview</div>
				<div class="max-h-120 overflow-y-auto rounded-sm border border-border bg-bg p-4">
					<MarkdownDoc blocks={previewParsed.blocks} />
				</div>
			</div>
		{/if}
	</div>

	<TextField label="Change note (optional)" bind:value={note} placeholder="What changed in this revision?" />

	<div class="flex flex-wrap items-center justify-between gap-3 border-t border-border pt-4">
		<div>
			{#if page}
				<Button variant="ghost-danger" label="Delete chapter" iconStart={Trash2} loading={deleting} onclick={remove} />
			{/if}
		</div>
		<div class="flex items-center gap-2">
			<Button variant="secondary" label="Cancel" onclick={onCancel} />
			<Button type="submit" variant="primary" label={page ? 'Save changes' : 'Publish chapter'} loading={saving} />
		</div>
	</div>
</form>
