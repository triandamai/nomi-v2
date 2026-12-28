<script lang="ts">
	import { colourCode } from '$lib/code/colour';

	type ProseSize = 'body' | 'compact' | 'article';

	type Props = {
		html: string;
		size?: ProseSize;
		dimmed?: boolean;
		class?: string;
	};

	let { html, size = 'body', dimmed = false, class: className = '' }: Props = $props();

	function wrapTables(raw: string): string {
		if (!raw.toLowerCase().includes('<table')) return raw;
		const tokenRe = /<\/?(?:table|pre)\b[^>]*>/gi;
		let out = '';
		let cursor = 0;
		let tableDepth = 0;
		let preDepth = 0;

		for (const match of raw.matchAll(tokenRe)) {
			const tag = match[0];
			const start = match.index ?? 0;
			const lower = tag.toLowerCase();
			const isClosing = lower.startsWith('</');
			const isPre = lower.startsWith('<pre') || lower.startsWith('</pre');
			const isTable = lower.startsWith('<table') || lower.startsWith('</table');

			if (isPre) {
				if (tableDepth === 0) {
					preDepth = isClosing ? Math.max(0, preDepth - 1) : preDepth + 1;
				}
				continue;
			}

			if (isTable && preDepth === 0) {
				if (!isClosing) {
					if (tableDepth === 0) {
						out += raw.slice(cursor, start) + '<div class="nv-table-scroll" data-nv-scroll tabindex="0">';
						cursor = start;
					}
					tableDepth += 1;
				} else if (tableDepth > 0) {
					tableDepth -= 1;
					if (tableDepth === 0) {
						const end = start + tag.length;
						out += raw.slice(cursor, end) + '</div>';
						cursor = end;
					}
				}
			}
		}

		out += raw.slice(cursor);
		if (tableDepth > 0) out += '</div>';
		return out;
	}

	const renderedHtml = $derived(wrapTables(html));

	let rootEl = $state<HTMLDivElement>();

	$effect(() => {
		void renderedHtml;
		if (!rootEl) return;
		for (const el of rootEl.querySelectorAll('pre')) {
			el.setAttribute('data-nv-scroll', '');
			if (!el.hasAttribute('tabindex')) el.setAttribute('tabindex', '0');
		}
		for (const el of rootEl.querySelectorAll('table')) {
			el.setAttribute('data-nv-scroll', '');
		}
	});
</script>

<div
	bind:this={rootEl}
	class={`nv-prose ${className}`.trim()}
	data-size={size}
	data-dimmed={dimmed ? 'true' : undefined}
	{@attach colourCode(renderedHtml)}
>
	{@html renderedHtml}
</div>

<style>
	.nv-prose {
		width: 100%;
		min-width: 0;
		font-size: var(--nv-text-body);
		line-height: 1.6;
		color: var(--nv-text);
		overflow-wrap: anywhere;
		user-select: text;
		-webkit-user-select: text;
		transition: opacity var(--nv-dur-fast) ease;
	}

	.nv-prose[data-size='compact'] {
		font-size: var(--nv-text-control);
		line-height: 1.5;
	}

	.nv-prose[data-dimmed='true'] {
		opacity: 0.45;
	}

	.nv-prose :global(:where(p, ul, ol, blockquote, pre, table, .nv-table-scroll, h1, h2, h3, h4, h5, h6, hr) + :where(p, ul, ol, blockquote, pre, table, .nv-table-scroll, h1, h2, h3, h4, h5, h6, hr)) {
		margin-top: 12px;
	}

	.nv-prose :global(:where(p, ul, ol, blockquote)) {
		max-width: 65ch;
	}

	.nv-prose :global(p) {
		margin: 0;
	}

	.nv-prose :global(strong) {
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.nv-prose :global(a) {
		color: var(--nv-text);
		text-decoration: underline;
		text-decoration-color: var(--nv-border-strong);
		text-underline-offset: 2px;
		border-radius: var(--nv-r-xs);
		transition: text-decoration-color var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.nv-prose :global(a:hover) {
			color: var(--nv-accent-text);
			text-decoration-color: var(--nv-accent);
		}
	}

	.nv-prose :global(:where(h1, h2)) {
		margin: 0;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.3;
		letter-spacing: -0.01em;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.nv-prose :global(:where(h3, h4, h5, h6)) {
		margin: 0;
		font-size: var(--nv-text-body);
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.4;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.nv-prose :global(:where(ul, ol)) {
		margin: 0;
		padding-inline-start: 20px;
	}

	.nv-prose :global(ul) {
		list-style: disc;
	}

	.nv-prose :global(ol) {
		list-style: decimal;
	}

	.nv-prose :global(li + li) {
		margin-top: 4px;
	}

	.nv-prose :global(li::marker) {
		color: var(--nv-text-3);
	}

	.nv-prose :global(blockquote) {
		margin: 0;
		border-inline-start: 2px solid var(--nv-border-strong);
		padding-inline-start: 13px;
		color: var(--nv-text-2);
	}

	.nv-prose :global(hr) {
		border: 0;
		border-top: 1px solid var(--nv-border);
	}

	.nv-prose :global(:not(pre) > code) {
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: 0.88em;
		padding: 1px 5px;
		border-radius: var(--nv-r-xs);
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.nv-prose :global(img) {
		max-width: 100%;
		height: auto;
		border-radius: var(--nv-r-sm);
		outline: 1px solid var(--nv-img-outline);
		outline-offset: -1px;
	}

	.nv-prose :global(pre) {
		box-sizing: border-box;
		margin: 0;
		max-width: 100%;
		overflow-x: auto;
		overscroll-behavior: contain;
		touch-action: pan-x pan-y;
		overflow-wrap: normal;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		line-height: 1.65;
		padding: 12px 14px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface) !important;
		color: var(--nv-text);
		box-shadow: var(--nv-specular);
	}

	.nv-prose :global(:where(p, ul, ol, blockquote, pre, table, .nv-table-scroll, h1, h2, h3, h4, h5, h6, hr) + pre) {
		margin-top: 16px;
	}

	.nv-prose :global(pre.shiki span) {
		color: light-dark(var(--shiki-light), var(--shiki-dark));
	}

	.nv-prose :global(.nv-table-scroll) {
		box-sizing: border-box;
		width: 100%;
		min-width: 0;
		max-width: 100%;
		overflow-x: auto;
		overscroll-behavior: contain;
		touch-action: pan-x pan-y;
		border-radius: var(--nv-r-sm);
	}

	.nv-prose :global(table) {
		display: table;
		width: 100%;
		margin: 0;
		border-collapse: collapse;
		font-size: var(--nv-text-control);
		font-variant-numeric: tabular-nums;
	}

	.nv-prose :global(th),
	.nv-prose :global(td) {
		padding: 8px 12px;
		border-bottom: 1px solid var(--nv-border);
		text-align: start;
		white-space: nowrap;
	}

	.nv-prose :global(th) {
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.nv-prose :global(:is(th, td)[align='center' i]) {
		text-align: center;
	}

	.nv-prose :global(:is(th, td)[align='right' i]),
	.nv-prose :global(:is(th, td)[data-numeric]:not([data-numeric='false'])) {
		text-align: end;
		font-variant-numeric: tabular-nums;
	}

	.nv-prose[data-size='article'] > :global(* + *) {
		margin-top: 14px;
	}

	.nv-prose[data-size='article'] > :global(* + :is(h1, h2, h3)) {
		margin-top: 28px;
	}

	.nv-prose[data-size='article'] > :global(:is(h1, h2, h3) + *) {
		margin-top: 8px;
	}
</style>
