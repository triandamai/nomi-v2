<script lang="ts">
	import { goto, invalidate } from '$app/navigation';
	import { ArrowLeft, ExternalLink } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import { fmtDateTime } from '$lib/domain/dates';
	import { buildTypeLabel, categoryLabel } from '$lib/domain/release-view';
	import { REQUIRED_APPROVALS, canApprove, canPublish, isLeader, validApprovals } from '$lib/domain/release-rules';
	import type { Release } from '$lib/domain/types';
	import PageHeader from '$lib/ui/PageHeader.svelte';
	import Person from '$lib/ui/Person.svelte';
	import Pill, { type Tone } from '$lib/ui/Pill.svelte';
	import Pipeline from '$lib/ui/Pipeline.svelte';
	import { FieldErrors, api, toast } from '$lib/ui/client.svelte';

	let { data } = $props();

	const SHA_LENGTH = 7;
	const NOT_CONNECTED = 'GitHub isn’t connected. Set DESK_GITHUB_TOKEN.';
	const STATUS: Record<Release['status'], { tone: Tone; label: string }> = {
		draft: { tone: 'info', label: 'Draft' },
		failed: { tone: 'stop', label: 'Failed' },
		published: { tone: 'go', label: 'Published' },
	};
	const ENVIRONMENT: Record<Release['environment'], string> = { staging: 'Staging', production: 'Production' };

	const release = $derived(data.release);
	const editable = $derived({ ...release, status: release.status === 'failed' ? ('draft' as const) : release.status });
	const published = $derived(release.status === 'published');

	let head = $state<{ sha: string | null; error: string | null } | null>(null);
	let headLoading = $state(true);
	let notes = $state('');
	let notesError = $state('');
	let busy = $state<'approve' | 'latest' | 'publish' | 'delete' | null>(null);
	let confirmDelete = $state(false);
	let pendingSave: Promise<void> | null = null;

	const savedNotes = $derived(release.notes);
	$effect(() => {
		notes = savedNotes;
	});

	$effect(() => {
		let cancelled = false;
		const pending = data.head;
		if (!pending) {
			head = null;
			headLoading = false;
			return;
		}
		headLoading = true;
		pending
			.then((result) => {
				if (!cancelled) head = result;
			})
			.catch(() => {
				if (!cancelled) head = { sha: null, error: 'Couldn’t check the branch head. Try again.' };
			})
			.finally(() => {
				if (!cancelled) headLoading = false;
			});
		return () => {
			cancelled = true;
		};
	});

	const headSha = $derived(head?.sha ?? null);
	const moved = $derived(!published && headSha !== null && headSha !== release.commitSha);
	const approvals = $derived(validApprovals(release));
	const approveRefusal = $derived(canApprove(editable, data.user.id));
	const publishRefusal = $derived.by(() => {
		if (!data.connected) return NOT_CONNECTED;
		if (headSha && release.status !== 'failed') return canPublish(editable, headSha, data.leaders, data.user.email);
		return canPublish(editable, release.commitSha, data.leaders, data.user.email);
	});
	const canDelete = $derived(!published && (data.user.role === 'admin' || data.user.id === release.createdBy));

	async function run(kind: NonNullable<typeof busy>, work: () => Promise<unknown>) {
		if (busy) return;
		busy = kind;
		try {
			await work();
		} catch (error) {
			if (error instanceof FieldErrors) toast(Object.values(error.errors)[0] ?? error.message);
		} finally {
			busy = null;
			await invalidate('desk:release');
		}
	}

	async function writeNotes() {
		notesError = '';
		try {
			await api('PATCH', `/api/releases/${release.id}`, { notes }, 'Notes saved.');
		} catch (error) {
			if (error instanceof FieldErrors) notesError = error.errors.notes ?? Object.values(error.errors)[0] ?? '';
		}
	}

	function saveNotes() {
		if (published || notes === savedNotes) return;
		const saving = writeNotes().finally(() => {
			if (pendingSave === saving) pendingSave = null;
		});
		pendingSave = saving;
	}

	const approve = () => run('approve', () => api('POST', `/api/releases/${release.id}/approve`));
	const useLatest = () => run('latest', () => api('POST', `/api/releases/${release.id}/latest`));
	const publish = () =>
		run('publish', async () => {
			await pendingSave;
			await api('POST', `/api/releases/${release.id}/publish`);
		});
	const remove = () =>
		run('delete', async () => {
			await api('DELETE', `/api/releases/${release.id}`, undefined, `Deleted the ${release.tag} draft.`);
			await goto('/releases');
		});
</script>

<a href="/releases" class="mb-4 inline-flex items-center gap-1.5 text-caption text-text-2 hover:text-text"><ArrowLeft size={14} strokeWidth={1.75} />All releases</a>

<PageHeader title={release.tag}>
	{#snippet actions()}
		{#if canDelete}
			{#if confirmDelete}
				<span class="text-caption text-text-2">Delete this draft?</span>
				<Button variant="danger" label="Delete" loading={busy === 'delete'} disabled={busy !== null} onclick={remove} />
				<Button variant="ghost" label="Keep" onclick={() => (confirmDelete = false)} />
			{:else}
				<Button variant="ghost-danger" label="Delete draft" onclick={() => (confirmDelete = true)} />
			{/if}
		{/if}
	{/snippet}
</PageHeader>

<div class="-mt-5 mb-8 flex flex-wrap items-center gap-x-3 gap-y-2 text-caption text-text-2">
	<Pill tone={STATUS[release.status].tone} label={STATUS[release.status].label} />
	<Pill tone="info" label={categoryLabel(release.category)} />
	{#if release.category === 'native'}
		<Pill tone={release.buildType === 'debug' ? 'warn' : 'muted'} label={buildTypeLabel(release.buildType)} />
	{/if}
	<span>{ENVIRONMENT[release.environment]}</span>
	<span class="font-mono break-all">{release.branch}</span>
	<a href={`${data.repo}/commit/${release.commitSha}`} target="_blank" rel="noopener noreferrer" class="font-mono text-text-2 underline-offset-2 hover:text-text hover:underline">{release.commitSha.slice(0, SHA_LENGTH)}</a>
	<span>{release.createdByName} · {fmtDateTime(release.createdAt)}</span>
</div>

<div class="flex flex-col gap-5">
	{#if !data.connected && !published}
		<div class="rounded-md border border-dashed border-border-strong px-4 py-3">
			<p class="text-ui text-text-2">{NOT_CONNECTED}</p>
		</div>
	{:else if headLoading && !published}
		<div class="h-11 animate-pulse rounded-md bg-surface-2 motion-reduce:animate-none" aria-busy="true" aria-label="Checking the branch head"></div>
	{:else if head?.error && !published}
		<div role="alert" class="flex flex-wrap items-center gap-3 rounded-md border border-danger bg-danger-bg px-4 py-3">
			<p class="min-w-0 flex-1 text-ui text-danger">{head.error}</p>
			<Button variant="secondary" label="Retry" onclick={() => invalidate('desk:release')} />
		</div>
	{:else if moved && headSha}
		<div role="status" class="flex flex-wrap items-center gap-3 rounded-md border border-warning bg-warning-bg px-4 py-3">
			<p class="min-w-0 flex-1 text-ui text-warning">{release.branch} moved to {headSha.slice(0, SHA_LENGTH)}. Use latest commit first.</p>
			<Button variant="secondary" label="Use latest commit" loading={busy === 'latest'} disabled={busy !== null} onclick={useLatest} />
		</div>
	{/if}

	{#if release.status === 'failed'}
		<div role="alert" class="flex flex-col gap-3 rounded-md border border-danger bg-danger-bg px-4 py-3">
			<p class="text-ui text-danger">{release.failure ? (release.failure.startsWith('GitHub ') ? release.failure : `GitHub said: ${release.failure}`) : 'Publishing failed.'}</p>
			<div class="flex flex-col items-start gap-1.5">
				<Button variant="secondary" label="Try again" loading={busy === 'publish'} disabled={busy !== null || publishRefusal !== null} onclick={publish} />
				{#if publishRefusal && !moved}<p class="text-caption text-text-2">{publishRefusal}</p>{/if}
			</div>
		</div>
	{/if}

	<div class="grid gap-5 lg:grid-cols-[minmax(0,1fr)_18rem]">
		<section class="flex min-w-0 flex-col gap-2" aria-label="Release notes">
			<label for="release-notes" class="font-mono text-label tracking-label text-text-3 uppercase">Notes</label>
			{#if published}
				<div id="release-notes" class="rounded-md border border-border bg-surface px-3 py-2.5 font-mono text-caption leading-relaxed whitespace-pre-wrap break-words">{release.notes}</div>
			{:else}
				<textarea id="release-notes" bind:value={notes} onblur={saveNotes} rows="16" aria-invalid={notesError ? 'true' : undefined} class={['w-full resize-y rounded-md border bg-surface px-3 py-2.5 font-mono text-caption leading-relaxed outline-none focus:border-accent focus:shadow-focus', notesError ? 'border-danger' : 'border-border-strong']}></textarea>
				{#if notesError}<p class="text-caption text-danger">{notesError}</p>{/if}
			{/if}
		</section>

		<aside class="flex flex-col gap-4">
			{#if release.environment === 'production'}
				<section class="flex flex-col gap-3 rounded-md border border-border bg-surface p-4" aria-label="Approvals">
					<h2 class="text-ui font-medium">{approvals.length} of {REQUIRED_APPROVALS} approvals</h2>
					{#if !published && isLeader(data.user.email, data.leaders)}
						<p class="text-caption text-text-2">You’re the founder or CTO, so you can publish without approvals.</p>
					{/if}
					{#if approvals.length}
						<ul class="flex flex-col gap-1.5 text-caption">
							{#each approvals as a (a.userId)}<li><Person name={a.name} /></li>{/each}
						</ul>
					{/if}
					{#if !published}
						{#if approveRefusal === null}
							<Button variant="secondary" label="Approve" loading={busy === 'approve'} disabled={busy !== null} onclick={approve} />
						{:else}
							<p class="text-caption text-text-3">{approveRefusal}</p>
						{/if}
					{/if}
				</section>
			{/if}

			{#if published}
				<p class="text-caption text-text-2">Published by {release.publishedByName} · {fmtDateTime(release.publishedAt)}</p>
			{:else if release.status === 'draft'}
				<div class="flex flex-col gap-1.5">
					<Button label={`Publish ${release.tag}`} loading={busy === 'publish'} disabled={busy !== null || headLoading || publishRefusal !== null} onclick={publish} />
					{#if publishRefusal && !moved}<p class="text-caption text-text-2">{publishRefusal}</p>{/if}
				</div>
			{/if}
		</aside>
	</div>

	{#if published}
		{#key release.id}<Pipeline {release} />{/key}
	{/if}

	{#if data.repo && published}
		<a href={`${data.repo}/releases/tag/${release.tag}`} target="_blank" rel="noopener noreferrer" class="inline-flex items-center gap-1.5 text-caption text-text-2 hover:text-text">Open {release.tag} on GitHub<ExternalLink size={12} strokeWidth={1.75} /></a>
	{/if}
</div>
