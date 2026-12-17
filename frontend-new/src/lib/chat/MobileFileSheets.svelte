<script lang="ts">
	import { tick } from 'svelte';
	import { ArrowUpRight, Cpu, Download, RotateCw, Sparkles } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';

	export type VisionMenuGroup = {
		group: string;
		models: { key: string; label: string; meta: string }[];
	};

	export type PdfViewerState = {
		id: string;
		name: string;
		meta: string;
		status: 'loading' | 'ready' | 'error';
		step: string;
		elapsed: string;
		note: string;
		errorBody?: string;
		page: number;
		attempt: number;
		downloadHref: string;
	};

	export type PhotoViewerState = {
		name: string;
		meta: string;
		src: string;
		where: string;
		downloadHref: string;
	};

	type Props = {
		visionOpen: boolean;
		visionGroups: VisionMenuGroup[];
		visionHidden?: string;
		pdf: PdfViewerState | null;
		photo: PhotoViewerState | null;
		onPickVision: (key: string) => void;
		onSendTextOnly: () => void;
		onCloseVision: () => void;
		onPdfLoaded: () => void;
		onPdfRetry: () => void;
		onCloseViewer: () => void;
	};

	let {
		visionOpen,
		visionGroups,
		visionHidden,
		pdf,
		photo,
		onPickVision,
		onSendTextOnly,
		onCloseVision,
		onPdfLoaded,
		onPdfRetry,
		onCloseViewer,
	}: Props = $props();

	let addOneLink = $state<HTMLAnchorElement>();
	const hasVisionModels = $derived(visionGroups.some((group) => group.models.length > 0));

	$effect(() => {
		if (!visionOpen || hasVisionModels) return;
		void tick().then(() => addOneLink?.focus());
	});
</script>

<Dialog open={visionOpen} title={hasVisionModels ? m.files_switch_model() : m.files_none_title()} onclose={onCloseVision}>
	<div class="mfs-list">
		{#each visionGroups as group (group.group)}
			<p class="mfs-head">{group.group}</p>
			{#each group.models as opt (opt.key)}
				<button type="button" class="mfs-row" onclick={() => onPickVision(opt.key)}>
					<span class="mfs-ic">
						<Icon icon={group.group === m.models_nomi_credits() ? Sparkles : Cpu} size={18} />
					</span>
					<span class="mfs-copy">
						<span class="mfs-label">{opt.label}</span>
						<span class="mfs-sub">{opt.meta}</span>
					</span>
				</button>
			{/each}
		{/each}
		{#if visionHidden}
			<p class="mfs-note">{visionHidden}</p>
		{/if}
		<div class="mfs-actions">
			<a bind:this={addOneLink} href="/settings/models" class="mfs-add-link">
				<span>{m.files_none_add()}</span>
				<Icon icon={ArrowUpRight} size={14} />
			</a>
			<Button variant="ghost" onclick={onSendTextOnly}>
				{m.files_send_text_only()}
			</Button>
		</div>
	</div>
</Dialog>

{#if pdf}
	<Dialog open title={pdf.name} subtitle={pdf.meta} size="lg" onclose={onCloseViewer}>
		<div class="mfs-pdf">
			{#if pdf.status === 'error'}
				<div class="mfs-pdf-state">
					<p class="mfs-state-title">{m.files_viewer_error_title()}</p>
					{#if pdf.errorBody}
						<p class="mfs-state-sub">{pdf.errorBody}</p>
					{/if}
					<div class="mfs-pdf-btns">
						<Button variant="primary" onclick={onPdfRetry}>
							<Icon icon={RotateCw} size={14} />
							<span>{m.action_retry()}</span>
						</Button>
						<Button variant="secondary" href={pdf.downloadHref}>
							<Icon icon={Download} size={14} />
							<span>Download</span>
						</Button>
					</div>
				</div>
			{:else}
				{#if pdf.status === 'loading'}
					<p class="mfs-loading">{pdf.step} · {pdf.elapsed}</p>
				{/if}
				{#key pdf.attempt}
					<iframe
						title={pdf.name}
						src="/attachments/{pdf.id}/content#page={pdf.page}"
						class="mfs-frame"
						onload={onPdfLoaded}
					></iframe>
				{/key}
				<div class="mfs-foot">
					<span class="mfs-foot-note">{pdf.note}</span>
					<Button variant="secondary" size="sm" href={pdf.downloadHref}>
						<Icon icon={Download} size={14} />
						<span>Download</span>
					</Button>
				</div>
			{/if}
		</div>
	</Dialog>
{/if}

{#if photo}
	<Dialog open title={photo.name} subtitle={photo.meta} size="lg" onclose={onCloseViewer}>
		<div class="mfs-photo">
			<img src={photo.src} alt={photo.name} class="mfs-photo-img" />
			<div class="mfs-foot">
				<span class="mfs-foot-note">{photo.where}</span>
				<Button variant="secondary" size="sm" href={photo.downloadHref}>
					<Icon icon={Download} size={14} />
					<span>Download</span>
				</Button>
			</div>
		</div>
	</Dialog>
{/if}

<style>
	.mfs-list {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.mfs-head {
		margin: 8px 0 2px;
		padding: 0 10px;
		font-family: var(--nv-font-mono);
		font-size: 11px;
		font-weight: 600;
		letter-spacing: 0.04em;
		text-transform: uppercase;
		color: var(--nv-text-3);
	}

	.mfs-row {
		display: flex;
		align-items: center;
		gap: 12px;
		width: 100%;
		min-height: 48px;
		padding: 10px 12px;
		border: 0;
		border-radius: 12px;
		background: transparent;
		color: var(--nv-text);
		text-align: left;
		cursor: pointer;
		touch-action: manipulation;
	}

	.mfs-row:active {
		background: var(--nv-surface-2);
	}

	.mfs-ic {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 22px;
		flex-shrink: 0;
		color: var(--nv-text-2);
	}

	.mfs-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 1px;
	}

	.mfs-label {
		font-size: 14.5px;
		font-weight: 500;
		color: var(--nv-text);
	}

	.mfs-sub {
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.mfs-note {
		margin: 6px 10px 2px;
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.mfs-actions {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding-top: 8px;
	}

	.mfs-add-link {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		min-height: 44px;
		padding: 0 14px;
		border-radius: 12px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface-2);
		color: var(--nv-text);
		font-size: 14px;
		font-weight: 500;
		text-decoration: none;
	}

	.mfs-actions :global(.nv-btn) {
		width: 100%;
		min-height: 44px;
	}

	.mfs-pdf {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.mfs-loading {
		margin: 0;
		font-family: var(--nv-font-mono);
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.mfs-frame {
		width: 100%;
		height: min(62dvh, 520px);
		border: 1px solid var(--nv-border);
		border-radius: 12px;
		background: var(--nv-surface);
	}

	.mfs-pdf-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		text-align: center;
		gap: 8px;
		padding: 24px 12px;
	}

	.mfs-state-title {
		margin: 0;
		font-size: 15px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.mfs-state-sub {
		margin: 0;
		font-size: 13px;
		color: var(--nv-text-2);
	}

	.mfs-pdf-btns {
		display: flex;
		gap: 8px;
		padding-top: 6px;
	}

	.mfs-photo {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.mfs-photo-img {
		display: block;
		width: 100%;
		max-height: min(64dvh, 540px);
		object-fit: contain;
		border-radius: 12px;
		background: var(--nv-surface-2);
	}

	.mfs-foot {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
	}

	.mfs-foot-note {
		min-width: 0;
		flex: 1;
		font-size: 12px;
		color: var(--nv-text-3);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
</style>
