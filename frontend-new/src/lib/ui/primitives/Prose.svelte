<script lang="ts">
	type ProseSize = 'body' | 'compact';

	type Props = {
		html: string;
		size?: ProseSize;
		dimmed?: boolean;
		class?: string;
	};

	let { html, size = 'body', dimmed = false, class: className = '' }: Props = $props();

	let rootEl = $state<HTMLDivElement>();

	$effect(() => {
		void html;
		if (!rootEl) return;
		for (const el of rootEl.querySelectorAll('pre, table')) {
			el.setAttribute('data-nv-scroll', '');
			if (!el.hasAttribute('tabindex')) el.setAttribute('tabindex', '0');
		}
	});
</script>

<div
	bind:this={rootEl}
	class={`nv-prose ${className}`.trim()}
	data-size={size}
	data-dimmed={dimmed ? 'true' : undefined}
>
	{@html html}
</div>

<style>
	.nv-prose {
		width: 100%;
		min-width: 0;
		font-size: var(--nv-text-body);
		line-height: 1.6;
		color: var(--nv-text-2);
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

	.nv-prose :global(:where(p, ul, ol, blockquote, pre, table, h1, h2, h3, h4, h5, h6, hr) + :where(p, ul, ol, blockquote, pre, table, h1, h2, h3, h4, h5, h6, hr)) {
		margin-top: 12px;
	}

	.nv-prose :global(:where(p, ul, ol, blockquote)) {
		max-width: 65ch;
	}

	.nv-prose :global(p) {
		margin: 0;
	}

	.nv-prose :global(strong) {
		font-weight: 600;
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
		font-weight: 600;
		line-height: 1.3;
		letter-spacing: -0.01em;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.nv-prose :global(:where(h3, h4, h5, h6)) {
		margin: 0;
		font-size: var(--nv-text-body);
		font-weight: 600;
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
		color: var(--nv-text-3);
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

	.nv-prose :global(pre.shiki span) {
		color: light-dark(var(--shiki-light), var(--shiki-dark));
	}

	.nv-prose :global(table) {
		display: block;
		max-width: 100%;
		overflow-x: auto;
		overscroll-behavior: contain;
		touch-action: pan-x pan-y;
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
		font-weight: 600;
		color: var(--nv-text);
	}
</style>
