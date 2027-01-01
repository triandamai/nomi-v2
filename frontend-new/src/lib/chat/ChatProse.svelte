<script lang="ts">
	import { colourCode } from '$lib/code/colour';

	type Props = {
		html: string;
		dimmed?: boolean;
		phone?: boolean;
	};
	let { html, dimmed = false, phone = false }: Props = $props();
</script>

<div class="cp-prose" data-phone={phone ? 'true' : undefined} data-dimmed={dimmed ? 'true' : undefined} {@attach colourCode(html)}>
	<!-- eslint-disable-next-line svelte/no-at-html-tags -->
	{@html html}
</div>

<style>
	.cp-prose {
		width: 100%;
		min-width: 0;
		font-size: var(--nv-text-body);
		line-height: 1.6;
		color: var(--nv-text-2);
		overflow-wrap: anywhere;
		transition: opacity var(--nv-dur-fast) ease;
	}

	.cp-prose[data-phone='true'] {
		font-size: 16px;
		line-height: 1.55;
		color: var(--nv-text);
	}

	.cp-prose[data-dimmed='true'] {
		opacity: 0.4;
	}

	.cp-prose :global(:where(p, ul, ol, blockquote, pre, table, h1, h2, h3, h4, h5, h6, hr) + :where(p, ul, ol, blockquote, pre, table, h1, h2, h3, h4, h5, h6, hr)) {
		margin-top: 12px;
	}

	.cp-prose :global(p) {
		margin: 0;
	}

	.cp-prose :global(strong) {
		font-weight: 600;
		color: var(--nv-text);
	}

	.cp-prose :global(a) {
		color: var(--nv-text);
		text-decoration: underline;
		text-decoration-color: var(--nv-border-strong);
		text-underline-offset: 2px;
		border-radius: 4px;
	}

	.cp-prose :global(a:hover) {
		text-decoration-color: var(--nv-text-2);
	}

	.cp-prose :global(:where(h1, h2, h3, h4, h5, h6)) {
		margin: 0;
		font-size: var(--nv-text-body);
		font-weight: 600;
		color: var(--nv-text);
	}

	.cp-prose :global(:where(ul, ol)) {
		margin: 0;
		padding-inline-start: 20px;
	}

	.cp-prose :global(ul) {
		list-style: disc;
	}

	.cp-prose :global(ol) {
		list-style: decimal;
	}

	.cp-prose :global(li + li) {
		margin-top: 4px;
	}

	.cp-prose :global(li::marker) {
		color: var(--nv-text-3);
	}

	.cp-prose :global(blockquote) {
		margin: 0;
		border-inline-start: 2px solid var(--nv-border-strong);
		padding-inline-start: 13px;
		color: var(--nv-text-3);
	}

	.cp-prose :global(hr) {
		border: 0;
		border-top: 1px solid var(--nv-border);
	}

	.cp-prose :global(:not(pre) > code) {
		font-family: var(--nv-font-mono);
		font-size: 0.87em;
		padding: 1px 5px;
		border-radius: 5px;
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.cp-prose :global(img) {
		max-width: 100%;
		height: auto;
		border-radius: var(--nv-r-sm);
	}

	.cp-prose :global(pre) {
		margin: 0;
		overflow-wrap: normal;
		font-family: var(--nv-font-mono);
		font-size: 13px;
		line-height: 1.65;
		padding: 12px 14px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface) !important;
		overflow-x: auto;
	}

	.cp-prose :global(pre.shiki span) {
		color: light-dark(var(--shiki-light), var(--shiki-dark));
	}

	.cp-prose :global(table) {
		display: block;
		max-width: 100%;
		overflow-x: auto;
		border-collapse: collapse;
		font-size: 13.5px;
	}

	.cp-prose :global(th),
	.cp-prose :global(td) {
		padding: 7px 11px;
		border-bottom: 1px solid var(--nv-border);
		text-align: left;
		white-space: nowrap;
	}

	.cp-prose :global(th) {
		font-weight: 600;
		color: var(--nv-text);
	}
</style>
