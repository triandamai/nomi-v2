<script lang="ts">
	import { Check, ChevronRight, Copy, FileCode2, FileDiff, Terminal } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '../primitives/Badge.svelte';

	export type DiffLine = {
		kind: 'context' | 'add' | 'del';
		old?: number;
		new?: number;
		text: string;
	};

	export type DiffHunk = {
		header: string;
		lines: DiffLine[];
	};

	export type DiffFile = {
		path: string;
		status: 'modified' | 'added' | 'deleted';
		hunks: DiffHunk[];
	};

	type Props = {
		kind: 'code' | 'diff' | 'shell';
		code?: string;
		language?: string;
		file?: string;
		files?: DiffFile[];
		command?: string;
		summary?: string;
		output?: string;
		exitCode?: number;
		cwd?: string;
		copyLabel?: string;
		copiedLabel?: string;
		onCopy?: (text: string) => void;
		class?: string;
	};

	let {
		kind,
		code = '',
		language,
		file,
		files = [],
		command = '',
		summary,
		output,
		exitCode,
		cwd,
		copyLabel = 'Copy',
		copiedLabel = 'Copied',
		onCopy,
		class: className = '',
	}: Props = $props();

	let copied = $state(false);
	let collapsed = $state<Record<number, boolean>>({});
	let outputOpen = $state(false);
	let timer: ReturnType<typeof setTimeout> | undefined;

	function triggerCopy(text: string) {
		onCopy?.(text);
		if (typeof navigator !== 'undefined') {
			void navigator.clipboard?.writeText(text).catch(() => undefined);
		}
		copied = true;
		clearTimeout(timer);
		timer = setTimeout(() => (copied = false), 1800);
	}

	function diffStats(diffFile: DiffFile): { added: number; removed: number } {
		let added = 0;
		let removed = 0;
		for (const hunk of diffFile.hunks) {
			for (const line of hunk.lines) {
				if (line.kind === 'add') added += 1;
				else if (line.kind === 'del') removed += 1;
			}
		}
		return { added, removed };
	}

	function toggleFile(index: number) {
		collapsed = { ...collapsed, [index]: !collapsed[index] };
	}
</script>

<section class={`cd-card ${className}`.trim()} data-kind={kind} aria-label={summary || file || command || kind}>
	{#if kind === 'code'}
		<header class="cd-head">
			<div class="cd-head-left">
				<Icon icon={FileCode2} size={14} />
				<span class="cd-title">{file || language || 'Code'}</span>
				{#if file && language}
					<Badge tone="neutral">{language}</Badge>
				{/if}
			</div>
			<button
				type="button"
				class="cd-copy"
				data-copied={copied ? 'true' : undefined}
				aria-label={copied ? copiedLabel : copyLabel}
				onclick={() => triggerCopy(code)}
			>
				<span class="cd-swap-wrap" aria-hidden="true">
					<span class="cd-swap-icon" data-shown={!copied ? 'true' : 'false'}>
						<Icon icon={Copy} size={13} />
					</span>
					<span class="cd-swap-icon" data-shown={copied ? 'true' : 'false'}>
						<Icon icon={Check} size={13} />
					</span>
				</span>
				<span>{copyLabel}</span>
			</button>
		</header>
		<div class="cd-scroll" data-nv-scroll role="region" aria-label={file || 'Code snippet'}>
			<pre class="cd-pre"><code>{code}</code></pre>
		</div>
	{:else if kind === 'shell'}
		<header class="cd-head">
			<div class="cd-head-left">
				<Icon icon={Terminal} size={14} />
				<span class="cd-title cd-title-human">{summary || cwd || 'Command run'}</span>
				{#if exitCode !== undefined}
					<Badge tone={exitCode === 0 ? 'accent' : 'danger'}>
						{exitCode === 0 ? 'Done' : 'Needs attention'}
					</Badge>
				{/if}
			</div>
			{#if output}
				<button
					type="button"
					class="cd-copy"
					aria-expanded={outputOpen}
					onclick={() => (outputOpen = !outputOpen)}
				>
					<span class="cd-chev" data-open={outputOpen ? 'true' : undefined} aria-hidden="true">
						<Icon icon={ChevronRight} size={13} />
					</span>
					<span>{outputOpen ? 'Hide log' : 'Show log'}</span>
				</button>
			{/if}
		</header>
		<div class="cd-scroll" data-nv-scroll role="region" aria-label="Command output">
			<div class="cd-cmd">
				<span class="cd-prompt" aria-hidden="true">$</span>
				<code>{command}</code>
			</div>
			{#if output && outputOpen}
				<pre class="cd-pre cd-out"><code>{output}</code></pre>
			{/if}
		</div>
	{:else}
		{#each files as diffFile, idx (idx)}
			{@const stats = diffStats(diffFile)}
			{@const isCollapsed = collapsed[idx] ?? (files.length > 1 && idx > 0)}
			<div class="cd-file-group">
				<button
					type="button"
					class="cd-file-head"
					aria-expanded={!isCollapsed}
					onclick={() => toggleFile(idx)}
				>
					<span class="cd-head-left">
						<span class="cd-chev" data-open={!isCollapsed ? 'true' : undefined} aria-hidden="true">
							<Icon icon={ChevronRight} size={13} />
						</span>
						<Icon icon={FileDiff} size={14} />
						<span class="cd-title">{diffFile.path}</span>
						{#if diffFile.status !== 'modified'}
							<Badge tone={diffFile.status === 'added' ? 'accent' : 'danger'}>
								{diffFile.status === 'added' ? 'Added' : 'Removed'}
							</Badge>
						{:else}
							<Badge tone="neutral">Updated</Badge>
						{/if}
					</span>
					<span class="cd-stats">
						{#if stats.added > 0}<span class="cd-add">+{stats.added}</span>{/if}
						{#if stats.removed > 0}<span class="cd-del">-{stats.removed}</span>{/if}
					</span>
				</button>
				{#if !isCollapsed}
					<div class="cd-scroll" data-nv-scroll role="region" aria-label={`Changes in ${diffFile.path}`}>
						{#each diffFile.hunks as hunk, hIdx (hIdx)}
							<table class="cd-diff-table">
								<tbody>
									{#each hunk.lines as line, lIdx (lIdx)}
										<tr data-diff={line.kind}>
											<td class="cd-ln">{line.old ?? ''}</td>
											<td class="cd-ln">{line.new ?? ''}</td>
											<td class="cd-sig" aria-hidden="true">
												{line.kind === 'add' ? '+' : line.kind === 'del' ? '-' : ' '}
											</td>
											<td class="cd-code-cell">{line.text}</td>
										</tr>
									{/each}
								</tbody>
							</table>
						{/each}
					</div>
				{/if}
			</div>
		{/each}
	{/if}
</section>

<style>
	.cd-card {
		container-type: inline-size;
		display: flex;
		width: 100%;
		min-width: 0;
		flex-direction: column;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.cd-head,
	.cd-file-head {
		display: flex;
		width: 100%;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 9px 14px;
		border: 0;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-rail);
		color: var(--nv-text-2);
		text-align: start;
	}

	.cd-file-head {
		min-height: 40px;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.cd-file-head:hover {
			background: var(--nv-surface-hover);
		}
	}

	.cd-file-group + .cd-file-group .cd-file-head {
		border-top: 1px solid var(--nv-border);
	}

	.cd-head-left {
		display: flex;
		min-width: 0;
		flex: 1;
		align-items: center;
		gap: 7px;
	}

	.cd-title {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-control);
		font-weight: 500;
		color: var(--nv-text);
	}

	.cd-title-human {
		font-family: inherit;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium, 500);
		letter-spacing: -0.01em;
	}

	.cd-copy {
		display: inline-flex;
		height: 30px;
		flex-shrink: 0;
		align-items: center;
		gap: 5px;
		padding: 0 10px;
		border-radius: var(--nv-r-xs);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-weight: 500;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: color var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.cd-copy:active {
		transform: scale(0.96);
	}

	.cd-copy[data-copied='true'] {
		color: var(--nv-accent-text);
		border-color: color-mix(in oklab, var(--nv-accent) 45%, var(--nv-border));
	}

	@media (hover: hover) and (pointer: fine) {
		.cd-copy:hover {
			color: var(--nv-text);
			border-color: var(--nv-border-strong);
		}
	}

	.cd-swap-wrap {
		display: grid;
		place-items: center;
		width: 13px;
		height: 13px;
	}

	.cd-swap-icon {
		grid-area: 1 / 1;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		transition: opacity var(--nv-dur-base) var(--nv-ease-out), transform var(--nv-dur-base) var(--nv-ease-out), filter var(--nv-dur-base) var(--nv-ease-out);
	}

	.cd-swap-icon[data-shown='false'] {
		opacity: 0;
		transform: scale(0.5);
		filter: blur(3px);
		pointer-events: none;
	}

	.cd-swap-icon[data-shown='true'] {
		opacity: 1;
		transform: scale(1);
		filter: blur(0);
	}

	.cd-chev {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		transition: transform var(--nv-dur-base) var(--nv-ease-out);
	}

	.cd-chev[data-open='true'] {
		transform: rotate(90deg);
	}

	@media (prefers-reduced-motion: reduce) {
		.cd-swap-icon {
			transition: opacity var(--nv-dur-fast) ease;
			transform: none;
			filter: none;
		}

		.cd-chev {
			transition: none;
		}
	}

	.cd-scroll {
		width: 100%;
		max-width: 100%;
		overflow-x: auto;
		overscroll-behavior: contain;
		touch-action: pan-x pan-y;
		background: var(--nv-bg);
	}

	@container (max-width: 440px) {
		.cd-file-head {
			min-height: 44px;
		}
	}

	.cd-pre {
		margin: 0;
		padding: 12px 14px;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: 12px;
		line-height: 1.6;
		color: var(--nv-text);
		tab-size: 2;
	}

	.cd-cmd {
		display: flex;
		align-items: baseline;
		gap: 8px;
		padding: 10px 14px;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: 12px;
		color: var(--nv-text);
		border-bottom: 1px solid var(--nv-border);
	}

	.cd-prompt {
		color: var(--nv-accent-text);
		user-select: none;
	}

	.cd-out {
		color: var(--nv-text-2);
	}

	.cd-stats {
		display: inline-flex;
		flex-shrink: 0;
		gap: 5px;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
	}

	.cd-add {
		color: var(--nv-accent-text);
	}

	.cd-del {
		color: var(--nv-danger);
	}

	.cd-diff-table {
		width: 100%;
		border-collapse: collapse;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: 12px;
		line-height: 1.55;
		font-variant-numeric: tabular-nums;
	}

	.cd-diff-table td {
		padding: 1px 8px;
		vertical-align: top;
	}

	.cd-ln {
		width: 34px;
		text-align: end;
		color: var(--nv-text-3);
		user-select: none;
	}

	.cd-sig {
		width: 16px;
		text-align: center;
		user-select: none;
	}

	.cd-code-cell {
		white-space: pre;
		color: var(--nv-text);
	}

	.cd-diff-table tr[data-diff='add'] {
		background: color-mix(in oklab, var(--nv-accent-soft) 72%, transparent);
	}

	.cd-diff-table tr[data-diff='add'] .cd-sig {
		color: var(--nv-accent-text);
	}

	.cd-diff-table tr[data-diff='del'] {
		background: color-mix(in oklab, var(--nv-danger-soft) 72%, transparent);
	}

	.cd-diff-table tr[data-diff='del'] .cd-sig {
		color: var(--nv-danger);
	}
</style>
