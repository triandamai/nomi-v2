<script lang="ts">
	import { Download, Eye, FileSpreadsheet, FileText, LoaderCircle, RotateCw, Trash2 } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { formatBytes, kindLabel } from '$lib/chat/attachments';
	import { toasts } from '$lib/toasts';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';

	export type MadeFileCard =
		| { id: string; status: 'generating'; name: string; step: string; startedAt: string }
		| { id: string; status: 'ready'; name: string; mime: string; size: number; rows?: number; summary: string }
		| { id: string; status: 'failed'; name: string; code: 'write_failed' | 'stopped' }
		| { id: string; status: 'deleted'; name: string; canRemake: boolean };

	type PreviewPayload = {
		name: string;
		summary?: string | null;
		rows?: string[][] | null;
		total_rows?: number;
		text?: string | null;
		truncated?: boolean;
	};

	type Props = {
		files: MadeFileCard[];
		api: string;
		onRemoved?: (fileId: string, canRemake: boolean) => void;
		onRemade?: (fileId: string) => void;
	};

	let { files, api, onRemoved, onRemade }: Props = $props();

	let busyId = $state<string | null>(null);
	let previewOpen = $state(false);
	let previewLoading = $state(false);
	let previewError = $state<string | null>(null);
	let previewData = $state<PreviewPayload | null>(null);
	let previewFileId = $state<string | null>(null);

	function isSpreadsheet(name: string, mime?: string): boolean {
		return /\.(csv|xlsx|xls)$/i.test(name) || Boolean(mime && /(csv|spreadsheet|excel)/i.test(mime));
	}

	function metaFor(file: Extract<MadeFileCard, { status: 'ready' }>): string {
		const parts = [kindLabel({ name: file.name, kind: '' }), formatBytes(file.size)];
		if (typeof file.rows === 'number' && file.rows > 0) {
			parts.push(file.rows === 1 ? '1 row' : `${file.rows} rows`);
		}
		return parts.join(' · ');
	}

	async function openPreview(file: Extract<MadeFileCard, { status: 'ready' }>) {
		previewFileId = file.id;
		previewData = null;
		previewError = null;
		previewLoading = true;
		previewOpen = true;
		try {
			const response = await fetch(`${api}/files/${encodeURIComponent(file.id)}/preview?rows=20`);
			if (!response.ok) {
				previewError = "Couldn't load a preview of this file. You can still download it.";
				return;
			}
			previewData = (await response.json()) as PreviewPayload;
		} catch {
			previewError = "Couldn't reach Nomi to preview this file. Try again or download it.";
		} finally {
			previewLoading = false;
		}
	}

	async function handleDelete(fileId: string) {
		if (busyId) return;
		busyId = fileId;
		try {
			const response = await fetch(`${api}/files/${encodeURIComponent(fileId)}`, { method: 'DELETE' });
			if (!response.ok) {
				toasts.show({ kind: 'error', title: "Couldn't delete that file. Try again." });
				return;
			}
			const report = (await response.json().catch(() => null)) as { sources_exist?: boolean | null } | null;
			onRemoved?.(fileId, report?.sources_exist !== false);
			toasts.show({ kind: 'success', title: 'File deleted' });
		} catch {
			toasts.show({ kind: 'error', title: "Couldn't reach Nomi. Try again." });
		} finally {
			busyId = null;
		}
	}

	async function handleRemake(fileId: string) {
		if (busyId) return;
		busyId = fileId;
		try {
			const response = await fetch(`${api}/files/${encodeURIComponent(fileId)}/remake`, { method: 'POST' });
			if (!response.ok) {
				toasts.show({ kind: 'error', title: "Couldn't ask the crew to remake this file right now." });
				return;
			}
			onRemade?.(fileId);
		} catch {
			toasts.show({ kind: 'error', title: "Couldn't reach Nomi. Try again." });
		} finally {
			busyId = null;
		}
	}
</script>

{#if files.length > 0}
	<div class="cmf-list" aria-label="Files made in this chat">
		{#each files as file (file.id)}
			<section class="cmf-card" data-status={file.status}>
				<div class="cmf-head">
					<span class="cmf-icon" aria-hidden="true">
						{#if file.status === 'generating'}
							<span class="cmf-spin"><Icon icon={LoaderCircle} size={16} /></span>
						{:else}
							<Icon icon={isSpreadsheet(file.name, file.status === 'ready' ? file.mime : undefined) ? FileSpreadsheet : FileText} size={16} />
						{/if}
					</span>
					<div class="cmf-copy">
						<span class="cmf-name">{file.name}</span>
						{#if file.status === 'generating'}
							<span class="cmf-meta">{file.step}</span>
						{:else if file.status === 'ready'}
							<span class="cmf-meta">{metaFor(file)}</span>
						{:else if file.status === 'failed'}
							<span class="cmf-meta cmf-err">
								{file.code === 'stopped' ? 'Stopped before the file finished.' : "Couldn't finish creating this file."}
							</span>
						{:else}
							<span class="cmf-meta">Deleted from this chat</span>
						{/if}
					</div>
				</div>

				{#if file.status === 'ready' && file.summary}
					<p class="cmf-summary">{file.summary}</p>
				{/if}

				{#if file.status === 'ready'}
					<div class="cmf-actions">
						<Button variant="secondary" size="sm" onclick={() => void openPreview(file)}>
							<Icon icon={Eye} size={13} />
							<span>Preview</span>
						</Button>
						<Button variant="secondary" size="sm" href="{api}/files/{encodeURIComponent(file.id)}/content?download">
							<Icon icon={Download} size={13} />
							<span>{m.files_download()}</span>
						</Button>
						<Button variant="ghost" size="sm" disabled={busyId === file.id} onclick={() => void handleRemake(file.id)}>
							<Icon icon={RotateCw} size={13} />
							<span>Remake</span>
						</Button>
						<Button variant="ghost" size="sm" disabled={busyId === file.id} onclick={() => void handleDelete(file.id)}>
							<Icon icon={Trash2} size={13} />
							<span>{m.files_remove()}</span>
						</Button>
					</div>
				{:else if file.status === 'deleted' && file.canRemake}
					<div class="cmf-actions">
						<Button variant="secondary" size="sm" disabled={busyId === file.id} onclick={() => void handleRemake(file.id)}>
							<Icon icon={RotateCw} size={13} />
							<span>Remake file</span>
						</Button>
					</div>
				{/if}
			</section>
		{/each}
	</div>
{/if}

<Dialog bind:open={previewOpen} title={previewData?.name ?? 'File preview'} subtitle={previewData?.summary ?? undefined} size="lg">
	{#if previewLoading}
		<div class="cmf-prev-state">
			<span class="cmf-spin"><Icon icon={LoaderCircle} size={18} /></span>
			<span>Loading preview…</span>
		</div>
	{:else if previewError}
		<p class="cmf-prev-err" role="alert">{previewError}</p>
	{:else if previewData?.rows && previewData.rows.length > 0}
		<div class="cmf-table-wrap">
			<table class="cmf-table">
				<thead>
					<tr>
						{#each previewData.rows[0] as cell, cidx (cidx)}
							<th>{cell}</th>
						{/each}
					</tr>
				</thead>
				<tbody>
					{#each previewData.rows.slice(1) as row, ridx (ridx)}
						<tr>
							{#each row as cell, cidx (cidx)}
								<td>{cell}</td>
							{/each}
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
		{#if previewData.truncated && previewData.total_rows}
			<p class="cmf-prev-foot">Showing first rows of {previewData.total_rows} total. Download for the full file.</p>
		{/if}
	{:else if previewData?.text}
		<pre class="cmf-pre"><code>{previewData.text}</code></pre>
		{#if previewData.truncated}
			<p class="cmf-prev-foot">Showing the beginning of the file. Download for the full file.</p>
		{/if}
	{:else}
		<p class="cmf-prev-foot">No preview available for this file.</p>
	{/if}
	{#snippet footer()}
		{#if previewFileId}
			<Button variant="secondary" href="{api}/files/{encodeURIComponent(previewFileId)}/content?download">
				<Icon icon={Download} size={14} />
				<span>{m.files_download()}</span>
			</Button>
		{/if}
		<Button variant="primary" onclick={() => (previewOpen = false)}>{m.action_close()}</Button>
	{/snippet}
</Dialog>

<style>
	.cmf-list {
		display: flex;
		flex-direction: column;
		gap: 8px;
		width: 100%;
	}

	.cmf-card {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		gap: 10px;
		padding: 12px 14px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.cmf-head {
		display: flex;
		align-items: center;
		gap: 10px;
		min-width: 0;
	}

	.cmf-icon {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		border-radius: var(--nv-r-sm);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
	}

	.cmf-spin {
		display: inline-flex;
		animation: cmf-rot 1s linear infinite;
	}

	@keyframes cmf-rot {
		to {
			transform: rotate(360deg);
		}
	}

	.cmf-copy {
		display: flex;
		flex: 1;
		min-width: 0;
		flex-direction: column;
		gap: 2px;
	}

	.cmf-name {
		font-size: 13.5px;
		font-weight: 600;
		color: var(--nv-text);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.cmf-meta {
		font-family: var(--nv-font-mono);
		font-size: 11.5px;
		color: var(--nv-text-3);
	}

	.cmf-err {
		font-family: inherit;
		color: var(--nv-danger);
	}

	.cmf-summary {
		margin: 0;
		font-size: 13px;
		line-height: 1.45;
		color: var(--nv-text-2);
	}

	.cmf-actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px;
	}

	.cmf-prev-state {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 16px 0;
		font-size: 13.5px;
		color: var(--nv-text-2);
	}

	.cmf-prev-err {
		margin: 0;
		font-size: 13.5px;
		color: var(--nv-danger);
	}

	.cmf-table-wrap {
		max-height: 52vh;
		overflow: auto;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-sm);
	}

	.cmf-table {
		width: 100%;
		border-collapse: collapse;
		font-size: 12.5px;
	}

	.cmf-table th,
	.cmf-table td {
		padding: 7px 10px;
		border-bottom: 1px solid var(--nv-border);
		text-align: left;
		white-space: nowrap;
	}

	.cmf-table thead th {
		position: sticky;
		top: 0;
		background: var(--nv-surface-2);
		font-weight: 600;
		color: var(--nv-text);
	}

	.cmf-pre {
		margin: 0;
		max-height: 52vh;
		overflow: auto;
		padding: 12px 14px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		font-family: var(--nv-font-mono);
		font-size: 12.5px;
		line-height: 1.55;
		color: var(--nv-text);
	}

	.cmf-prev-foot {
		margin: 10px 0 0;
		font-size: 12px;
		color: var(--nv-text-3);
	}

	@container (max-width: 440px) {
		.cmf-actions {
			display: grid;
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.cmf-actions :global(.nv-btn) {
			width: 100%;
			min-height: 40px;
		}
	}
</style>
