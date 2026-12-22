<script lang="ts">
	import { Check, ChevronDown, ChevronUp, Copy, Sparkles, SquareTerminal, Trash2 } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	export type ConsoleLine = {
		time: string;
		level: 'ok' | 'info' | 'warn' | 'err';
		text: string;
	};

	const DEFAULT_LINES: ConsoleLine[] = [
		{ time: '14:04:01', level: 'info', text: 'Preparing preview build' },
		{ time: '14:04:03', level: 'ok', text: 'v3 built cleanly · 0 errors (2.4s)' },
		{ time: '14:04:04', level: 'ok', text: 'Preview ready on warung-kopi.nomi.build' },
	];

	type Props = {
		open?: boolean;
		lines?: ConsoleLine[];
		title?: string;
		emptyLabel?: string;
		fixLabel?: string;
		clearLabel?: string;
		copyLabel?: string;
		copiedLabel?: string;
		onClear?: () => void;
		onCopy?: (text: string) => void;
		onFix?: (errorLines: ConsoleLine[]) => void;
		class?: string;
	};

	let {
		open = $bindable(false),
		lines,
		title = 'Console',
		emptyLabel = 'No console output yet.',
		fixLabel = 'Ask Koda to fix',
		clearLabel = 'Clear',
		copyLabel = 'Copy',
		copiedLabel = 'Copied',
		onClear,
		onCopy,
		onFix,
		class: className = '',
	}: Props = $props();

	let copied = $state(false);
	let copyTimer: ReturnType<typeof setTimeout> | undefined;

	const resolvedLines = $derived(lines === undefined ? DEFAULT_LINES : lines);
	const errorLines = $derived(resolvedLines.filter((l) => l.level === 'err'));
	const warnCount = $derived(resolvedLines.filter((l) => l.level === 'warn').length);
	const errCount = $derived(errorLines.length);
	const statusText = $derived(
		errCount === 0 ? '0 errors' : errCount === 1 ? '1 error' : `${errCount} errors`,
	);

	function handleCopy() {
		const payload = resolvedLines.map((l) => `[${l.time}] ${l.text}`).join('\n');
		onCopy?.(payload);
		if (typeof navigator !== 'undefined') {
			void navigator.clipboard?.writeText(payload).catch(() => undefined);
		}
		copied = true;
		clearTimeout(copyTimer);
		copyTimer = setTimeout(() => {
			copied = false;
		}, 1600);
	}

	function keyboardScroll(node: HTMLElement) {
		node.tabIndex = 0;
	}
</script>

<div class={`bc-dock ${className}`.trim()}>
	<div class="bc-head">
		<button type="button" class="bc-bar" aria-expanded={open} onclick={() => (open = !open)}>
			<span class="bc-left">
				<Icon icon={SquareTerminal} size={14} />
				<span class="bc-title">{title}</span>
				<span class="bc-status" data-err={errCount > 0}>
					{statusText}
				</span>
				{#if warnCount > 0}
					<span class="bc-warn">
						{warnCount === 1 ? '1 warning' : `${warnCount} warnings`}
					</span>
				{/if}
			</span>
			<Icon icon={open ? ChevronDown : ChevronUp} size={14} />
		</button>

		{#if (open && resolvedLines.length > 0 && (onCopy || onClear)) || (errCount > 0 && onFix)}
			<div class="bc-actions">
				{#if open && resolvedLines.length > 0 && (onCopy || onClear)}
					<div class="bc-secondary">
						{#if onCopy}
							<button
								type="button"
								class="bc-btn bc-copy"
								data-copied={copied ? 'true' : undefined}
								aria-label={copied ? copiedLabel : copyLabel}
								onclick={handleCopy}
							>
								<span class="bc-swap-wrap" aria-hidden="true">
									<span class="bc-swap-ic" data-shown={!copied ? 'true' : 'false'}>
										<Icon icon={Copy} size={13} />
									</span>
									<span class="bc-swap-ic" data-shown={copied ? 'true' : 'false'}>
										<Icon icon={Check} size={13} />
									</span>
								</span>
								<span>{copyLabel}</span>
							</button>
						{/if}
						{#if onClear}
							<button type="button" class="bc-btn" onclick={() => onClear?.()}>
								<Icon icon={Trash2} size={13} />
								<span>{clearLabel}</span>
							</button>
						{/if}
					</div>
				{/if}
				{#if errCount > 0 && onFix}
					<button type="button" class="bc-fix" onclick={() => onFix?.(errorLines)}>
						<Icon icon={Sparkles} size={13} />
						<span>{fixLabel}</span>
					</button>
				{/if}
			</div>
		{/if}
	</div>

	{#if open}
		<div class="bc-body" data-nv-scroll="" role="region" aria-label="Console output" use:keyboardScroll>
			{#if resolvedLines.length === 0}
				<p class="bc-empty">{emptyLabel}</p>
			{:else}
				{#each resolvedLines as line, idx (idx)}
					<div class="bc-line" data-level={line.level}>
						<span class="bc-time">{line.time}</span>
						<span class="bc-text">{line.text}</span>
					</div>
				{/each}
			{/if}
		</div>
	{/if}
</div>

<style>
	.bc-dock {
		width: 100%;
		min-width: 0;
		container-type: inline-size;
		overflow: hidden;
		border: 0;
		border-top: 1px solid var(--nv-border);
		border-radius: 0;
		background: var(--nv-rail);
	}

	.bc-head {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.bc-bar {
		display: flex;
		flex: 1;
		min-width: 0;
		min-height: 36px;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 0 14px;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.bc-bar:hover {
			color: var(--nv-text);
		}
	}

	.bc-left {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
		flex-wrap: wrap;
	}

	.bc-title {
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.bc-status {
		color: var(--nv-accent-text);
		font-weight: var(--nv-weight-medium, 500);
		font-variant-numeric: tabular-nums;
	}

	.bc-status[data-err='true'] {
		color: var(--nv-danger);
	}

	.bc-warn {
		color: var(--nv-warn);
		font-weight: 500;
		font-variant-numeric: tabular-nums;
	}

	.bc-actions,
	.bc-secondary {
		display: flex;
		align-items: center;
		gap: 6px;
		flex-shrink: 0;
	}

	.bc-actions {
		padding-inline-end: 12px;
	}

	.bc-btn,
	.bc-fix {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 5px;
		height: 28px;
		padding: 0 9px;
		border-radius: var(--nv-r-sm);
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		white-space: nowrap;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.bc-btn {
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
	}

	.bc-copy[data-copied='true'] {
		color: var(--nv-accent-text);
		border-color: color-mix(in oklab, var(--nv-accent) 45%, var(--nv-border));
	}

	.bc-fix {
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	.bc-btn:active,
	.bc-fix:active {
		transform: scale(0.97);
	}

	@media (hover: hover) and (pointer: fine) {
		.bc-btn:hover {
			background: var(--nv-surface-hover);
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
		}

		.bc-fix:hover {
			filter: brightness(1.06);
		}
	}

	.bc-swap-wrap {
		display: grid;
		place-items: center;
		width: 13px;
		height: 13px;
	}

	.bc-swap-ic {
		grid-area: 1 / 1;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		transition:
			opacity var(--nv-dur-base) var(--nv-ease-out),
			transform var(--nv-dur-base) var(--nv-ease-out),
			filter var(--nv-dur-base) var(--nv-ease-out);
	}

	.bc-swap-ic[data-shown='false'] {
		opacity: 0;
		transform: scale(0.5);
		filter: blur(3px);
		pointer-events: none;
	}

	.bc-swap-ic[data-shown='true'] {
		opacity: 1;
		transform: scale(1);
		filter: blur(0);
	}

	@media (prefers-reduced-motion: reduce) {
		.bc-swap-ic {
			transition: opacity var(--nv-dur-fast) ease;
			transform: none;
			filter: none;
		}
	}

	.bc-body {
		display: flex;
		max-height: 160px;
		width: 100%;
		max-width: 100%;
		flex-direction: column;
		gap: 4px;
		overflow: auto;
		overscroll-behavior: contain;
		touch-action: pan-x pan-y;
		padding: 8px 14px 12px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-bg);
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		line-height: 1.55;
		user-select: text;
		-webkit-user-select: text;
	}

	.bc-empty {
		margin: 0;
		font-family: inherit;
		color: var(--nv-text-3);
	}

	.bc-line {
		display: flex;
		gap: 10px;
		color: var(--nv-text-2);
		white-space: pre;
	}

	.bc-line[data-level='ok'] {
		color: var(--nv-accent-text);
	}

	.bc-line[data-level='warn'] {
		color: var(--nv-warn);
	}

	.bc-line[data-level='err'] {
		color: var(--nv-danger);
	}

	.bc-time {
		color: var(--nv-text-3);
		flex-shrink: 0;
		font-variant-numeric: tabular-nums;
	}

	.bc-text {
		flex-shrink: 0;
	}

	@container (max-width: 440px) {
		.bc-head {
			flex-direction: column;
			align-items: stretch;
			gap: 0;
		}

		.bc-bar {
			min-height: 44px;
			padding: 6px 12px;
		}

		.bc-actions {
			display: flex;
			flex-direction: column;
			align-items: stretch;
			gap: 8px;
			padding: 8px 10px 10px;
			border-top: 1px solid var(--nv-border);
		}

		.bc-secondary {
			display: grid;
			width: 100%;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
			gap: 8px;
		}

		.bc-btn,
		.bc-fix {
			height: auto;
			min-height: 44px;
			width: 100%;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
		}
	}
</style>
