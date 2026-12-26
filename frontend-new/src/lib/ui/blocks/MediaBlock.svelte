<script lang="ts">
	import { ArrowUpRight, Brain, ChevronDown, ChevronRight, FileText, Globe, ImageOff, Pause, Play, Undo2, Volume2 } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '../primitives/Badge.svelte';
	import Button from '../primitives/Button.svelte';
	import Dialog from '../primitives/Dialog.svelte';

	export type MediaImage = {
		url: string;
		aspect?: string;
		alt?: string;
		state?: 'waiting' | 'made' | 'failed';
	};

	export type MediaSource = {
		title: string;
		detail?: string;
		kind: 'web' | 'file';
		href?: string;
		fileId?: string;
		pages?: number[];
	};

	type Props = {
		kind: 'image' | 'voice' | 'sources' | 'memory';
		images?: MediaImage[];
		compact?: boolean;
		audioUrl?: string;
		transcript?: string;
		voiceLabel?: string;
		sources?: MediaSource[];
		memoryMode?: 'used' | 'saved';
		facts?: string[];
		undone?: boolean;
		undoLabel?: string;
		onOpenFile?: (source: MediaSource) => void;
		onUndoMemory?: () => void;
		class?: string;
	};

	let {
		kind,
		images = [],
		compact = false,
		audioUrl = '',
		transcript = '',
		voiceLabel = 'Voice message',
		sources = [],
		memoryMode = 'used',
		facts = [],
		undone = false,
		undoLabel = 'Undo',
		onOpenFile,
		onUndoMemory,
		class: className = '',
	}: Props = $props();

	let lightbox = $state<MediaImage | null>(null);
	let audioEl = $state<HTMLAudioElement | null>(null);
	let playing = $state(false);
	let currentTime = $state(0);
	let duration = $state(0);
	let transcriptOpen = $state(false);
	let memoryOpen = $state(false);

	function formatTime(sec: number): string {
		if (!Number.isFinite(sec) || sec <= 0) return '0:00';
		const mins = Math.floor(sec / 60);
		const rem = Math.floor(sec % 60);
		return `${mins}:${rem.toString().padStart(2, '0')}`;
	}

	function toggleAudio() {
		if (!audioEl) return;
		if (playing) {
			audioEl.pause();
			playing = false;
		} else {
			void audioEl.play().catch(() => undefined);
			playing = true;
		}
	}

	const progressPct = $derived(duration > 0 ? Math.min(100, (currentTime / duration) * 100) : 0);
	const memorySummary = $derived(
		memoryMode === 'saved'
			? undone
				? 'Forgotten'
				: facts.length === 1
					? 'Saved 1 note for next time'
					: `Saved ${facts.length} notes for next time`
			: facts.length === 1
				? 'Using 1 saved note'
				: `Using ${facts.length} saved notes`,
	);
</script>

{#if kind === 'image'}
	<div class={`mb-gallery ${className}`.trim()} data-count={images.length === 1 ? 'single' : 'multi'} data-compact={compact || undefined}>
		{#each images as img, idx (idx)}
			{#if img.state === 'waiting' || img.state === 'failed'}
				<div class="mb-img-tile" role="img" aria-label={img.alt} data-state={img.state}>
					{#if img.state === 'failed'}<Icon icon={ImageOff} size={16} />{/if}
				</div>
			{:else}
				<button
					type="button"
					class="mb-img-btn"
					aria-label={img.alt || `View image ${idx + 1}`}
					onclick={() => (lightbox = img)}
				>
					<img src={img.url} alt={img.alt || ''} class="mb-img" loading="lazy" />
				</button>
			{/if}
		{/each}
	</div>
	<Dialog
		open={lightbox !== null}
		title={lightbox?.alt || 'Generated image'}
		size="lg"
		onclose={() => (lightbox = null)}
	>
		{#if lightbox}
			<img src={lightbox.url} alt={lightbox.alt || ''} class="mb-lightbox-img" />
		{/if}
	</Dialog>
{:else if kind === 'voice'}
	<section class={`mb-card ${className}`.trim()} aria-label={voiceLabel}>
		<div class="mb-voice">
			<button
				type="button"
				class="mb-play"
				aria-label={playing ? 'Pause audio' : 'Play audio'}
				onclick={toggleAudio}
			>
				<Icon icon={playing ? Pause : Play} size={15} />
			</button>
			<div class="mb-voice-mid">
				<div class="mb-voice-top">
					<span class="mb-voice-label">
						<Icon icon={Volume2} size={13} />
						<span>{voiceLabel}</span>
					</span>
					<span class="mb-timer">{formatTime(currentTime)} / {formatTime(duration)}</span>
				</div>
				<div class="mb-bar" aria-hidden="true">
					<span class="mb-bar-fill" style={`transform:scaleX(${progressPct / 100})`}></span>
				</div>
			</div>
			{#if audioUrl}
				<audio
					bind:this={audioEl}
					src={audioUrl}
					ontimeupdate={() => (currentTime = audioEl?.currentTime ?? 0)}
					onloadedmetadata={() => (duration = audioEl?.duration ?? 0)}
					onended={() => (playing = false)}
				></audio>
			{/if}
		</div>
		{#if transcript}
			<div class="mb-transcript-wrap">
				<button
					type="button"
					class="mb-disclosure"
					aria-expanded={transcriptOpen}
					onclick={() => (transcriptOpen = !transcriptOpen)}
				>
					<Icon icon={transcriptOpen ? ChevronDown : ChevronRight} size={13} />
					<span>{transcriptOpen ? 'Hide transcript' : 'Read transcript'}</span>
				</button>
				{#if transcriptOpen}
					<p class="mb-transcript">{transcript}</p>
				{/if}
			</div>
		{/if}
	</section>
{:else if kind === 'sources'}
	<section class={`mb-sources ${className}`.trim()} aria-label="Sources">
		<ol class="mb-source-list">
			{#each sources as src, idx (idx)}
				<li>
					{#if src.kind === 'web' && src.href}
						<a href={src.href} target="_blank" rel="noopener noreferrer" class="mb-source-chip">
							<span class="mb-cite">{idx + 1}</span>
							<Icon icon={Globe} size={12} />
							<span class="mb-src-title">{src.title}</span>
							{#if src.detail}<span class="mb-src-detail">{src.detail}</span>{/if}
							<Icon icon={ArrowUpRight} size={12} />
						</a>
					{:else}
						<button type="button" class="mb-source-chip" onclick={() => onOpenFile?.(src)}>
							<span class="mb-cite">{idx + 1}</span>
							<Icon icon={FileText} size={12} />
							<span class="mb-src-title">{src.title}</span>
							{#if src.pages?.length}
								<Badge tone="neutral">p. {src.pages.join(', ')}</Badge>
							{:else if src.detail}
								<span class="mb-src-detail">{src.detail}</span>
							{/if}
						</button>
					{/if}
				</li>
			{/each}
		</ol>
	</section>
{:else}
	<div class={`mb-memory ${className}`.trim()} data-mode={memoryMode}>
		<div class="mb-memory-row">
			<button
				type="button"
				class="mb-mem-trigger"
				aria-expanded={memoryOpen}
				onclick={() => (memoryOpen = !memoryOpen)}
			>
				<Icon icon={Brain} size={13} />
				<span>{memorySummary}</span>
				<Icon icon={memoryOpen ? ChevronDown : ChevronRight} size={12} />
			</button>
			{#if memoryMode === 'saved' && !undone && onUndoMemory}
				<Button variant="ghost" size="sm" onclick={() => onUndoMemory?.()}>
					<Icon icon={Undo2} size={12} />
					<span>{undoLabel}</span>
				</Button>
			{/if}
		</div>
		{#if memoryOpen && facts.length > 0}
			<ul class="mb-facts">
				{#each facts as fact, idx (idx)}
					<li>{fact}</li>
				{/each}
			</ul>
		{/if}
	</div>
{/if}

<style>
	.mb-gallery {
		display: grid;
		width: 100%;
		gap: 8px;
		grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
	}

	.mb-gallery[data-count='single'] {
		max-width: 360px;
	}

	.mb-img-btn {
		display: block;
		width: 100%;
		padding: 0;
		overflow: hidden;
		border: 0;
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface-2);
		cursor: pointer;
	}

	.mb-img {
		display: block;
		width: 100%;
		height: auto;
		object-fit: cover;
		outline: 1px solid var(--nv-img-outline);
		outline-offset: -1px;
	}

	.mb-gallery[data-compact] {
		max-width: none;
		grid-template-columns: repeat(auto-fill, minmax(96px, 1fr));
	}

	.mb-gallery[data-compact] :is(.mb-img-btn, .mb-img-tile) {
		aspect-ratio: 4 / 3;
		border-radius: var(--nv-r-md);
	}

	.mb-gallery[data-compact] .mb-img {
		height: 100%;
	}

	.mb-img-tile {
		display: grid;
		aspect-ratio: 4 / 3;
		place-items: center;
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface-2);
		color: var(--nv-text-3);
	}

	@media (prefers-reduced-motion: no-preference) {
		.mb-img-tile[data-state='waiting'] {
			animation: mb-waiting 1.6s ease-in-out infinite alternate;
		}
	}

	@keyframes mb-waiting {
		to {
			opacity: 0.55;
		}
	}

	.mb-lightbox-img {
		display: block;
		width: 100%;
		max-height: 70dvh;
		object-fit: contain;
		border-radius: var(--nv-r-md);
	}

	.mb-card {
		container-type: inline-size;
		display: flex;
		width: 100%;
		flex-direction: column;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.mb-voice {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 12px 14px;
	}

	.mb-play {
		display: inline-flex;
		width: 44px;
		height: 44px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-pill);
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition: transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.mb-play:active {
		transform: scale(0.95);
	}

	.mb-voice-mid {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 7px;
	}

	.mb-voice-top {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.mb-voice-label {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		font-size: var(--nv-text-body);
		font-weight: 500;
		color: var(--nv-text);
	}

	.mb-timer {
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.mb-bar {
		height: 4px;
		overflow: hidden;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
	}

	.mb-bar-fill {
		display: block;
		width: 100%;
		height: 100%;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		transform-origin: left center;
		transition: transform var(--nv-dur-fast) linear;
	}

	.mb-transcript-wrap {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 8px 14px 10px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.mb-disclosure {
		display: inline-flex;
		width: fit-content;
		min-height: 32px;
		align-items: center;
		gap: 5px;
		padding: 2px 0;
		border: 0;
		background: transparent;
		font-size: var(--nv-text-meta);
		font-weight: 500;
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
	}

	.mb-transcript {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.55;
		color: var(--nv-text-2);
	}

	.mb-sources {
		display: flex;
		width: 100%;
	}

	.mb-source-list {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.mb-source-chip {
		display: inline-flex;
		min-height: 36px;
		max-width: 100%;
		align-items: center;
		gap: 6px;
		padding: 4px 10px 4px 6px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		text-decoration: none;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: border-color var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.mb-source-chip:active {
		transform: scale(0.97);
	}

	@media (hover: hover) and (pointer: fine) {
		.mb-source-chip:hover {
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
		}
	}

	.mb-cite {
		display: inline-flex;
		width: 18px;
		height: 18px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text);
	}

	.mb-src-title {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-weight: 500;
		color: var(--nv-text);
	}

	.mb-src-detail {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.mb-memory {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.mb-memory-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px;
	}

	.mb-mem-trigger {
		display: inline-flex;
		min-height: 36px;
		align-items: center;
		gap: 6px;
		padding: 3px 10px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-weight: 500;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: border-color var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.mb-mem-trigger:active {
		transform: scale(0.97);
	}

	@media (hover: hover) and (pointer: fine) {
		.mb-mem-trigger:hover {
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
		}
	}

	.mb-facts {
		display: flex;
		flex-direction: column;
		gap: 4px;
		margin: 0;
		padding: 8px 12px 8px 24px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
		font-size: var(--nv-text-body);
		line-height: 1.45;
		color: var(--nv-text-2);
	}
</style>
