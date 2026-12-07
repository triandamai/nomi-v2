<script lang="ts">
	import {
		Cloud,
		ExternalLink,
		FileSpreadsheet,
		FileText,
		Grid2x2,
		Link2,
		List,
		Presentation,
		Trash2,
		Unlink,
		Upload,
	} from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import { formatBytes } from '$lib/domain/projects';
	import type { GoogleConnectionInfo, Issue, Member, Project, ProjectFile } from '$lib/domain/types';
	import { api, apiFormData, openIssue } from '$lib/ui/client.svelte';
	import { timeAgo } from '$lib/ui/ws';
	import FileKindIcon from './FileKindIcon.svelte';

	let {
		project,
		files,
		issues,
		members,
		google,
		currentUserId,
	}: {
		project: Project;
		files: ProjectFile[];
		issues: Issue[];
		members: Member[];
		google: GoogleConnectionInfo;
		currentUserId: number;
	} = $props();

	let viewMode = $state<'grid' | 'list'>('grid');
	let filter = $state<'all' | 'gdoc' | 'gsheet' | 'gslide' | 'other'>('all');
	let showLinkForm = $state(false);
	let showCreateDoc = $state<null | 'gdoc' | 'gsheet' | 'gslide'>(null);
	let linkTitle = $state('');
	let linkUrl = $state('');
	let linkIssueId = $state<number | null>(null);
	let docTitle = $state('');
	let docIssueId = $state<number | null>(null);
	let uploading = $state(false);
	let fileInput = $state<HTMLInputElement>();

	const filteredFiles = $derived(
		files.filter((f) => {
			if (filter === 'all') return true;
			if (filter === 'other') return !['gdoc', 'gsheet', 'gslide'].includes(f.fileKind);
			return f.fileKind === filter;
		}),
	);

	const memberName = (id: number | null) => members.find((m) => m.id === id)?.name ?? 'Team';
	const issueById = (id: number | null) => (id ? issues.find((i) => i.id === id) ?? null : null);

	async function attachLink(e: SubmitEvent) {
		e.preventDefault();
		if (!linkTitle.trim() || !linkUrl.trim()) return;
		await api(
			'POST',
			`/api/projects/${project.id}/files`,
			{ title: linkTitle.trim(), url: linkUrl.trim(), issueId: linkIssueId },
			'File link added',
		);
		linkTitle = '';
		linkUrl = '';
		linkIssueId = null;
		showLinkForm = false;
	}

	async function createDriveDoc(e: SubmitEvent) {
		e.preventDefault();
		if (!showCreateDoc || !docTitle.trim()) return;
		const created = await api<ProjectFile>(
			'POST',
			`/api/projects/${project.id}/files`,
			{ action: 'create_drive_doc', title: docTitle.trim(), kind: showCreateDoc, issueId: docIssueId, shareWithTeam: true },
			'Created in your Google Drive',
		);
		docTitle = '';
		docIssueId = null;
		showCreateDoc = null;
		if (created?.url) window.open(created.url, '_blank', 'noopener');
	}

	async function onFileChosen(e: Event) {
		const input = e.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		if (!file) return;
		uploading = true;
		try {
			const form = new FormData();
			form.set('file', file);
			form.set('shareWithTeam', 'true');
			await apiFormData(`/api/projects/${project.id}/files`, form, `Uploaded ${file.name} to Google Drive`);
		} finally {
			uploading = false;
			input.value = '';
		}
	}

	async function removeFile(f: ProjectFile, trashInDrive: boolean) {
		const msg = trashInDrive ? 'Moved to Google Drive trash & removed' : 'Unlinked from Nomi Portal';
		await api('DELETE', `/api/projects/${project.id}/files/${f.id}${trashInDrive ? '?trashInDrive=true' : ''}`, undefined, msg);
	}
</script>

<div class="mx-auto flex w-full max-w-[1200px] flex-col gap-5 p-5 md:p-6">
	<!-- Google Drive Connection Banner -->
	<div class="flex flex-wrap items-center justify-between gap-4 rounded-md border border-border bg-surface p-4">
		<div class="flex min-w-0 items-center gap-3">
			<span class={['inline-flex size-9 shrink-0 items-center justify-center rounded-sm', google.connected ? 'bg-accent-bg text-accent' : 'bg-surface-2 text-text-2']}>
				<Cloud size={18} strokeWidth={1.75} />
			</span>
			<div class="min-w-0">
				{#if google.connected}
					<p class="text-ui font-medium text-text">
						Connected to Google Drive <span class="font-mono text-caption text-accent">· {google.googleEmail}</span>
					</p>
					<p class="text-caption text-text-3">Uploads & new Docs/Sheets/Slides save directly into <span class="font-mono">Nomi Portal / {project.key}</span> on your Drive.</p>
				{:else}
					<p class="text-ui font-medium text-text">Connect your Google account for Drive storage</p>
					<p class="text-caption text-text-3">
						Upload files, create Google Docs / Sheets / Slides directly in your own Drive, or attach any Drive link right now.
					</p>
				{/if}
			</div>
		</div>

		<div class="flex flex-wrap items-center gap-2">
			{#if google.connected}
				<input bind:this={fileInput} type="file" class="hidden" onchange={onFileChosen} />
				<Button iconStart={Upload} label={uploading ? 'Uploading…' : 'Upload to Drive'} disabled={uploading} onclick={() => fileInput?.click()} />
				<Button variant="secondary" iconStart={FileText} label="New Doc" onclick={() => { showCreateDoc = 'gdoc'; showLinkForm = false; }} />
				<Button variant="secondary" iconStart={FileSpreadsheet} label="New Sheet" onclick={() => { showCreateDoc = 'gsheet'; showLinkForm = false; }} />
				<Button variant="secondary" iconStart={Presentation} label="New Slide" onclick={() => { showCreateDoc = 'gslide'; showLinkForm = false; }} />
			{:else}
				<a
					href="/api/auth/google/connect?next=/projects/{project.key}?tab=files"
					class="inline-flex h-8 items-center gap-1.5 rounded-sm bg-accent px-3 text-caption font-medium text-accent-ink hover:opacity-90"
				>
					<Cloud size={14} /> Connect Google Drive
				</a>
			{/if}
			<Button variant="secondary" iconStart={Link2} label="Attach link" onclick={() => { showLinkForm = !showLinkForm; showCreateDoc = null; }} />
		</div>
	</div>

	<!-- Create New Google Doc / Sheet / Slide Form -->
	{#if showCreateDoc}
		<form onsubmit={createDriveDoc} class="flex flex-wrap items-end gap-3 rounded-md border border-accent bg-surface p-4">
			<div class="min-w-56 flex-1">
				<label for="gd-title" class="mb-1 block font-mono text-label tracking-label text-text-3 uppercase">
					New {showCreateDoc === 'gdoc' ? 'Google Doc' : showCreateDoc === 'gsheet' ? 'Google Sheet' : 'Google Slide'} title
				</label>
				<input id="gd-title" bind:value={docTitle} placeholder="e.g. Q1 Launch Cost Model" class="h-9 w-full rounded-sm border border-border bg-bg px-3 text-ui outline-none focus:border-accent" />
			</div>
			<div class="w-56">
				<label for="gd-issue" class="mb-1 block font-mono text-label tracking-label text-text-3 uppercase">Link to issue (optional)</label>
				<select id="gd-issue" bind:value={docIssueId} class="h-9 w-full rounded-sm border border-border bg-bg px-2.5 text-caption outline-none focus:border-accent">
					<option value={null}>Project-wide</option>
					{#each issues.filter((i) => !i.archived) as i (i.id)}
						<option value={i.id}>{i.key} · {i.title.slice(0, 34)}</option>
					{/each}
				</select>
			</div>
			<Button type="submit" label="Create & Open" />
			<Button variant="ghost" label="Cancel" onclick={() => (showCreateDoc = null)} />
		</form>
	{/if}

	<!-- Attach Any Google Drive / Docs / Sheets / Slides / Figma / URL Link -->
	{#if showLinkForm}
		<form onsubmit={attachLink} class="grid gap-3 rounded-md border border-border-strong bg-surface p-4 sm:grid-cols-[minmax(0,1fr)_minmax(0,1.2fr)_200px_auto]">
			<input bind:value={linkTitle} placeholder="Document or file title" class="h-9 rounded-sm border border-border bg-bg px-3 text-ui outline-none focus:border-accent" />
			<input bind:value={linkUrl} placeholder="https://docs.google.com/… or Drive / Figma / GitHub URL" class="h-9 rounded-sm border border-border bg-bg px-3 text-ui outline-none focus:border-accent" />
			<select bind:value={linkIssueId} class="h-9 rounded-sm border border-border bg-bg px-2.5 text-caption outline-none focus:border-accent">
				<option value={null}>Project-wide</option>
				{#each issues.filter((i) => !i.archived) as i (i.id)}
					<option value={i.id}>{i.key} · {i.title.slice(0, 28)}</option>
				{/each}
			</select>
			<div class="flex items-center gap-1.5">
				<Button type="submit" label="Save" />
				<Button variant="ghost" label="Cancel" onclick={() => (showLinkForm = false)} />
			</div>
		</form>
	{/if}

	<!-- Filter & Grid/List Switch -->
	<div class="flex flex-wrap items-center justify-between gap-2">
		<div class="flex flex-wrap items-center gap-1">
			{#each [
				['all', 'All'],
				['gdoc', 'Google Docs'],
				['gsheet', 'Sheets'],
				['gslide', 'Slides'],
				['other', 'Other & Links'],
			] as [k, l] (k)}
				<button
					type="button"
					onclick={() => (filter = k as typeof filter)}
					class={[
						'h-7 rounded-sm border px-2.5 text-caption transition-colors',
						filter === k ? 'border-border-strong bg-surface-2 font-medium text-text' : 'border-transparent text-text-3 hover:text-text',
					]}
				>
					{l}
				</button>
			{/each}
		</div>
		<div class="inline-flex rounded-sm border border-border bg-surface p-0.5">
			<button type="button" onclick={() => (viewMode = 'grid')} aria-label="Grid view" class={['rounded-xs p-1.5', viewMode === 'grid' ? 'bg-surface-2 text-text' : 'text-text-3 hover:text-text']}>
				<Grid2x2 size={14} />
			</button>
			<button type="button" onclick={() => (viewMode = 'list')} aria-label="List view" class={['rounded-xs p-1.5', viewMode === 'list' ? 'bg-surface-2 text-text' : 'text-text-3 hover:text-text']}>
				<List size={14} />
			</button>
		</div>
	</div>

	<!-- Files Grid / List -->
	{#if viewMode === 'grid'}
		<div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
			{#each filteredFiles as f (f.id)}
				{@const linked = issueById(f.issueId)}
				{@const canTrash = f.managedByPortal && Boolean(f.driveFileId) && f.driveOwnerUserId === currentUserId}
				<div class="group flex flex-col gap-3 rounded-md border border-border bg-surface p-4 transition-colors hover:border-border-strong">
					<div class="flex items-start gap-3">
						<FileKindIcon kind={f.fileKind} size="md" />
						<div class="min-w-0 flex-1">
							<a href={f.url} target="_blank" rel="noopener" class="flex items-center gap-1.5 text-ui font-medium text-text hover:underline">
								<span class="truncate">{f.title}</span>
								<ExternalLink size={12} class="shrink-0 text-text-3" />
							</a>
							<p class="mt-0.5 text-caption text-text-3">
								{memberName(f.addedBy)} · {timeAgo(f.createdAt)}{#if f.sizeBytes} · {formatBytes(f.sizeBytes)}{/if}
							</p>
						</div>
					</div>
					<div class="mt-auto flex items-center justify-between gap-2 border-t border-border pt-2.5 text-label">
						{#if linked}
							<button type="button" onclick={() => openIssue(linked.id)} class="rounded-xs border border-border px-1.5 py-0.5 font-mono text-text-2 hover:border-accent hover:text-text">
								{linked.key}
							</button>
						{:else}
							<span class="font-mono text-text-3">{f.managedByPortal ? 'Google Drive' : 'Linked resource'}</span>
						{/if}
						<div class="flex items-center gap-1">
							<button
								type="button"
								onclick={() => removeFile(f, false)}
								title="Unlink from Nomi Portal (keeps file in Drive)"
								class="inline-flex items-center gap-1 rounded-xs px-1.5 py-1 text-text-3 hover:bg-surface-2 hover:text-text"
							>
								<Unlink size={12} /> Unlink
							</button>
							{#if canTrash}
								<button
									type="button"
									onclick={() => removeFile(f, true)}
									title="Move file to Google Drive trash and remove"
									class="inline-flex items-center gap-1 rounded-xs px-1.5 py-1 text-text-3 hover:bg-danger-bg hover:text-danger"
								>
									<Trash2 size={12} /> Trash
								</button>
							{/if}
						</div>
					</div>
				</div>
			{:else}
				<div class="col-span-full rounded-md border border-dashed border-border-strong px-6 py-12 text-center">
					<p class="text-ui font-medium text-text">No files attached yet</p>
					<p class="mt-1 text-caption text-text-3">Connect Google Drive to upload or create Docs/Sheets/Slides, or attach any existing Drive link above.</p>
				</div>
			{/each}
		</div>
	{:else}
		<div class="overflow-hidden rounded-md border border-border bg-surface">
			<div class="divide-y divide-border">
				{#each filteredFiles as f (f.id)}
					{@const linked = issueById(f.issueId)}
					{@const canTrash = f.managedByPortal && Boolean(f.driveFileId) && f.driveOwnerUserId === currentUserId}
					<div class="flex items-center gap-3 px-4 py-2.5 hover:bg-surface-2/40">
						<FileKindIcon kind={f.fileKind} size="sm" />
						<a href={f.url} target="_blank" rel="noopener" class="min-w-0 flex-1 truncate text-ui font-medium text-text hover:underline">{f.title}</a>
						{#if linked}
							<button type="button" onclick={() => openIssue(linked.id)} class="shrink-0 rounded-xs border border-border px-1.5 py-0.5 font-mono text-label text-text-2">{linked.key}</button>
						{/if}
						<span class="hidden shrink-0 text-caption text-text-3 sm:inline">{memberName(f.addedBy)}</span>
						<span class="hidden w-16 shrink-0 text-right font-mono text-label text-text-3 md:inline">{formatBytes(f.sizeBytes) || '—'}</span>
						<button type="button" onclick={() => removeFile(f, false)} title="Unlink" class="text-text-3 hover:text-text"><Unlink size={13} /></button>
						{#if canTrash}
							<button type="button" onclick={() => removeFile(f, true)} title="Move to Drive trash" class="text-text-3 hover:text-danger"><Trash2 size={13} /></button>
						{/if}
					</div>
				{:else}
					<p class="px-6 py-10 text-center text-caption text-text-3">No files match this filter.</p>
				{/each}
			</div>
		</div>
	{/if}
</div>
