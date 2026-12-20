<script lang="ts" module>
	export type LegalLinkItem = { href: string; label: string; current?: boolean };
	export type LegalHistoryRow = { version: string; effective: string | null; material: boolean; current: boolean; shown: boolean; href: string; pdf: string };
</script>

<script lang="ts">
	import { ChevronDown, Download, History, Info, List } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import LanguageSwitch from './LanguageSwitch.svelte';
	import OperatorCard from './OperatorCard.svelte';
	import PdfLink from './PdfLink.svelte';
	import type { LegalLang } from './links';

	type Props = {
		lang: LegalLang;
		title: string;
		summary: string;
		version: string;
		effective: string | null;
		updated: string | null;
		html: string;
		toc: { id: string; label: string }[];
		pdf: string;
		hrefs: Record<LegalLang, string>;
		documents: LegalLinkItem[];
		history?: LegalHistoryRow[];
		older?: { currentHref: string } | null;
	};
	let { lang, title, summary, version, effective, updated, html, toc, pdf, hrefs, documents, history = [], older = null }: Props = $props();
	const HISTORY = 'riwayat-versi';
	const locale = $derived({ locale: lang });

	const sections = $derived(toc.map((item) => ({ href: `#${item.id}`, label: item.label })));
	let active = $state<string | undefined>(undefined);
	let article: HTMLElement | undefined = $state();

	function follow() {
		if (!article) return;
		const passed = [...article.querySelectorAll<HTMLElement>('h2[id]')].filter((heading) => heading.getBoundingClientRect().top <= 128);
		active = `#${(passed.at(-1) ?? article.querySelector<HTMLElement>('h2[id]'))?.id ?? ''}`;
	}
	$effect(() => {
		void html;
		follow();
	});
</script>

<svelte:window onscroll={follow} />

<div class="ld-shell">
	<article bind:this={article} lang={lang} class="ld-article">
		<header class="ld-head">
			<p class="ld-eyebrow">{m.legal_eyebrow_version({ version }, locale)}</p>
			<h1 class="ld-title">{title}</h1>
			{#if summary.trim()}
				<p class="ld-lead">{summary}</p>
			{/if}
			{#if effective || updated || history.length > 0}
				<p class="ld-meta">
					{#if effective}<span>{m.legal_effective({ date: effective }, locale)}</span>{/if}
					{#if effective && updated}<span aria-hidden="true">·</span>{/if}
					{#if updated}<span>{m.legal_updated({ date: updated }, locale)}</span>{/if}
					{#if history.length > 0}
						{#if effective || updated}<span aria-hidden="true">·</span>{/if}
						<a href="#{HISTORY}" class="ld-meta-link ld-controls">{m.legal_history({}, locale)}</a>
					{/if}
				</p>
			{/if}
			<div class="ld-action-bar ld-controls">
				<LanguageSwitch {lang} {hrefs} />
				<PdfLink href={pdf} label={m.legal_download_pdf({}, locale)} />
			</div>
		</header>

		{#if sections.length > 0}
			<details class="ld-toc-mobile">
				<summary class="ld-toc-summary">
					<span class="ld-toc-icon"><Icon icon={List} size={15} /></span>
					<span class="ld-toc-label">{m.legal_on_page_count({ count: String(toc.length) }, locale)}</span>
					<span class="ld-toc-chevron"><Icon icon={ChevronDown} size={15} /></span>
				</summary>
				<ul class="ld-toc-mobile-list">
					{#each sections as section (section.href)}
						<li><a href={section.href} class="ld-toc-mobile-link">{section.label}</a></li>
					{/each}
				</ul>
			</details>
		{/if}

		{#if older}
			<p class="ld-notice ld-notice-warn">
				<span class="ld-notice-icon ld-notice-icon-warn"><Icon icon={History} size={15} /></span>
				<span class="ld-notice-text">
					{m.legal_older_notice({ version }, locale)}
					<a href={older.currentHref} class="ld-notice-link ld-controls">{m.legal_older_current({}, locale)}</a>
				</span>
			</p>
		{/if}

		<p class="ld-notice">
			<span class="ld-notice-icon"><Icon icon={Info} size={15} /></span>
			<span class="ld-notice-text">{m.legal_binding_notice({}, locale)}</span>
		</p>

		{#if html.trim()}
			<div class="ld-prose">
				<!-- eslint-disable-next-line svelte/no-at-html-tags -->
				{@html html}
			</div>
		{/if}

		{#if history.length > 0}
			<section id={HISTORY} aria-labelledby="{HISTORY}-title" class="ld-history ld-controls">
				<h2 id="{HISTORY}-title" class="ld-eyebrow">{m.legal_history({}, locale)}</h2>
				<ul class="ld-history-list">
					{#each history as row (row.version)}
						<li class="ld-history-row">
							<span class="ld-history-meta">
								{#if row.shown}
									<span class="ld-history-ver">{m.legal_history_version({ version: row.version }, locale)}</span>
								{:else}
									<a href={row.href} class="ld-history-ver ld-history-ver-link">{m.legal_history_version({ version: row.version }, locale)}</a>
								{/if}
								{#if row.effective}<span class="ld-history-muted"> · {m.legal_effective({ date: row.effective }, locale)}</span>{/if}
								{#if row.current}<span class="ld-history-muted"> · {m.legal_history_current({}, locale)}</span>{/if}
								{#if row.material}<span class="ld-history-muted"> · {m.legal_history_material({}, locale)}</span>{/if}
							</span>
							<a href={row.pdf} download aria-label={m.legal_download_pdf_of({ title: `${title} ${row.version}` }, locale)} class="ld-history-dl">
								<Icon icon={Download} size={15} />
							</a>
						</li>
					{/each}
				</ul>
			</section>
		{/if}

		<OperatorCard {lang} />
	</article>

	{#if sections.length > 0 || documents.length > 0}
		<aside class="ld-rail">
			{#if sections.length > 0}
				<nav class="ld-nav" aria-label={m.legal_on_page({}, locale)}>
					<p class="ld-eyebrow">{m.legal_on_page({}, locale)}</p>
					<ul class="ld-nav-list">
						{#each sections as section (section.href)}
							{@const current = section.href === (active ?? sections[0]?.href)}
							<li>
								<a href={section.href} class="ld-nav-link" aria-current={current ? 'location' : undefined}>
									{section.label}
								</a>
							</li>
						{/each}
					</ul>
				</nav>
			{/if}

			{#if documents.length > 0}
				<nav class="ld-nav" class:ld-nav-divided={sections.length > 0} aria-label={m.legal_documents({}, locale)}>
					<p class="ld-eyebrow">{m.legal_documents({}, locale)}</p>
					<ul class="ld-nav-list">
						{#each documents as doc (doc.href)}
							<li>
								<a href={doc.href} class="ld-nav-link" aria-current={doc.current ? 'location' : undefined}>
									{doc.label}
								</a>
							</li>
						{/each}
					</ul>
				</nav>
			{/if}
		</aside>
	{/if}
</div>

<style>
	.ld-shell {
		width: var(--ps-column, min(980px, 100% - 40px));
		margin-inline: auto;
		padding-block: clamp(28px, 5vw, 56px) clamp(56px, 8vw, 104px);
		display: flex;
		flex-direction: column;
		gap: 28px;
	}

	@media (min-width: 1024px) {
		.ld-shell {
			display: grid;
			grid-template-columns: minmax(0, 680px) 224px;
			justify-content: space-between;
			align-items: start;
			gap: 48px;
		}
	}

	.ld-article {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 24px;
	}

	.ld-head {
		display: flex;
		flex-direction: column;
		gap: 10px;
		padding-bottom: 24px;
		border-bottom: 1px solid var(--nv-border);
	}

	.ld-eyebrow {
		margin: 0;
		font-family: var(--nm-mono);
		font-size: 11px;
		font-weight: 500;
		letter-spacing: 0.08em;
		text-transform: uppercase;
		color: var(--nv-text-3);
	}

	.ld-title {
		margin: 0;
		font-size: clamp(30px, 3.8vw, 42px);
		font-weight: 600;
		line-height: 1.08;
		letter-spacing: -0.03em;
		color: var(--nv-text);
		text-wrap: balance;
		overflow-wrap: anywhere;
	}

	.ld-lead {
		margin: 4px 0 0;
		max-width: 58ch;
		font-size: clamp(16px, 1.3vw, 17.5px);
		line-height: 1.55;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.ld-meta {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 4px 8px;
		margin: 4px 0 0;
		font-size: 13px;
		line-height: 1.5;
		color: var(--nv-text-3);
	}

	.ld-meta-link {
		color: var(--nv-text-2);
		text-decoration: underline;
		text-underline-offset: 3px;
	}

	.ld-meta-link:hover {
		color: var(--nv-text);
	}

	.ld-action-bar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 10px;
		margin-top: 10px;
	}

	.ld-toc-mobile {
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		overflow: hidden;
	}

	@media (min-width: 1024px) {
		.ld-toc-mobile {
			display: none;
		}
	}

	.ld-toc-summary {
		display: flex;
		align-items: center;
		gap: 10px;
		min-height: 46px;
		padding: 0 16px;
		font-size: 14px;
		font-weight: 500;
		color: var(--nv-text-2);
		list-style: none;
		cursor: pointer;
	}

	.ld-toc-summary::-webkit-details-marker {
		display: none;
	}

	.ld-toc-icon,
	.ld-toc-chevron {
		display: inline-flex;
		color: var(--nv-text-3);
	}

	.ld-toc-label {
		min-width: 0;
		flex: 1;
	}

	.ld-toc-chevron {
		transition: transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ld-toc-mobile[open] .ld-toc-chevron {
		transform: rotate(180deg);
	}

	.ld-toc-mobile-list {
		display: flex;
		flex-direction: column;
		margin: 0;
		padding: 6px 16px 10px;
		border-top: 1px solid var(--nv-border);
		list-style: none;
	}

	.ld-toc-mobile-link {
		display: flex;
		align-items: center;
		min-height: 40px;
		font-size: 14px;
		color: var(--nv-text-2);
		text-decoration: none;
	}

	.ld-toc-mobile-link:hover {
		color: var(--nv-text);
	}

	.ld-notice {
		display: flex;
		align-items: flex-start;
		gap: 10px;
		margin: 0;
		padding: 13px 16px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		font-size: 13.5px;
		line-height: 1.55;
		color: var(--nv-text-2);
	}

	.ld-notice-warn {
		border-color: color-mix(in oklab, var(--nv-warn) 32%, transparent);
		background: var(--nv-warn-soft);
		color: var(--nv-text);
	}

	.ld-notice-icon {
		display: inline-flex;
		flex-shrink: 0;
		margin-top: 3px;
		color: var(--nv-text-3);
	}

	.ld-notice-icon-warn {
		color: var(--nv-warn);
	}

	.ld-notice-text {
		min-width: 0;
		flex: 1;
	}

	.ld-notice-link {
		margin-inline-start: 6px;
		color: var(--nv-text);
		font-weight: 600;
		text-decoration: underline;
		text-underline-offset: 3px;
	}

	.ld-prose {
		font-size: 15.5px;
		line-height: 1.7;
		color: var(--nv-text-2);
	}

	.ld-prose :global(h2) {
		margin: 36px 0 12px;
		font-size: clamp(19px, 1.8vw, 22px);
		line-height: 1.3;
		font-weight: 600;
		letter-spacing: -0.02em;
		color: var(--nv-text);
		scroll-margin-top: 88px;
	}

	.ld-prose :global(h3) {
		margin: 24px 0 8px;
		font-size: 16.5px;
		line-height: 1.35;
		font-weight: 600;
		color: var(--nv-text);
	}

	.ld-prose :global(:first-child) {
		margin-top: 0;
	}

	.ld-prose :global(p),
	.ld-prose :global(ul),
	.ld-prose :global(ol),
	.ld-prose :global(blockquote),
	.ld-prose :global(table) {
		margin: 0 0 14px;
	}

	.ld-prose :global(ul),
	.ld-prose :global(ol) {
		padding-left: 22px;
	}

	.ld-prose :global(ul) {
		list-style: disc;
	}

	.ld-prose :global(ol) {
		list-style: decimal;
	}

	.ld-prose :global(li + li) {
		margin-top: 6px;
	}

	.ld-prose :global(strong) {
		font-weight: 600;
		color: var(--nv-text);
	}

	.ld-prose :global(a) {
		color: var(--nv-accent-text);
		font-weight: 500;
		text-decoration: underline;
		text-decoration-color: color-mix(in oklab, currentColor 38%, transparent);
		text-underline-offset: 3px;
		transition: text-decoration-color var(--nv-dur-fast) ease;
	}

	.ld-prose :global(a:hover) {
		text-decoration-color: currentColor;
	}

	.ld-prose :global(blockquote) {
		padding: 13px 16px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		font-size: 14px;
		line-height: 1.6;
	}

	.ld-prose :global(blockquote p:last-child) {
		margin: 0;
	}

	.ld-prose :global(code) {
		font-family: var(--nm-mono);
		font-size: 0.875em;
	}

	.ld-prose :global(hr) {
		margin: 28px 0;
		border: 0;
		border-top: 1px solid var(--nv-border);
	}

	.ld-prose :global(table) {
		width: 100%;
		border-collapse: collapse;
		border-top: 1px solid var(--nv-border);
		font-size: 13.5px;
		line-height: 1.55;
	}

	.ld-prose :global(thead) {
		display: none;
	}

	.ld-prose :global(tr) {
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: 11px 0;
		border-bottom: 1px solid var(--nv-border);
	}

	.ld-prose :global(td) {
		color: var(--nv-text);
		text-align: left;
	}

	.ld-prose :global(td:first-child) {
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.ld-prose :global(tr:has(td:nth-child(3)) td:not(:first-child)::before) {
		content: attr(data-label) ': ';
		color: var(--nv-text-3);
	}

	@media (min-width: 768px) {
		.ld-prose :global(thead) {
			display: table-header-group;
		}

		.ld-prose :global(tr) {
			display: table-row;
			padding: 0;
		}

		.ld-prose :global(th),
		.ld-prose :global(td) {
			padding: 11px 16px 11px 0;
			vertical-align: top;
			text-align: left;
		}

		.ld-prose :global(th) {
			font-family: var(--nm-mono);
			font-size: 11px;
			font-weight: 500;
			letter-spacing: 0.06em;
			text-transform: uppercase;
			color: var(--nv-text-3);
			border-bottom: 1px solid var(--nv-border);
		}

		.ld-prose :global(td:first-child) {
			width: 168px;
			font-size: 13.5px;
			color: var(--nv-text-3);
		}

		.ld-prose :global(tr:has(td:nth-child(3)) td:first-child) {
			width: auto;
		}

		.ld-prose :global(tr:has(td:nth-child(3)) td:not(:first-child)::before) {
			content: none;
		}
	}

	.ld-history {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding-top: 8px;
		scroll-margin-top: 88px;
	}

	.ld-history-list {
		display: flex;
		flex-direction: column;
		margin: 0;
		padding: 0;
		list-style: none;
		border-top: 1px solid var(--nv-border);
	}

	.ld-history-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 12px 0;
		border-bottom: 1px solid var(--nv-border);
		font-size: 14px;
		line-height: 1.5;
	}

	.ld-history-meta {
		min-width: 0;
		flex: 1;
	}

	.ld-history-ver {
		font-weight: 600;
		color: var(--nv-text);
	}

	.ld-history-ver-link {
		text-decoration: underline;
		text-underline-offset: 3px;
	}

	.ld-history-muted {
		color: var(--nv-text-3);
	}

	.ld-history-dl {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 34px;
		height: 34px;
		flex-shrink: 0;
		border-radius: var(--nv-r-sm);
		color: var(--nv-text-3);
		transition:
			background-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	.ld-history-dl:hover {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.ld-rail {
		display: none;
	}

	@media (min-width: 1024px) {
		.ld-rail {
			position: sticky;
			top: 88px;
			display: flex;
			flex-direction: column;
			gap: 24px;
			padding-top: 4px;
		}
	}

	.ld-nav {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.ld-nav-divided {
		padding-top: 24px;
		border-top: 1px solid var(--nv-border);
	}

	.ld-nav-list {
		display: flex;
		flex-direction: column;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.ld-nav-link {
		display: block;
		padding: 6px 0 6px 12px;
		border-left: 1px solid var(--nv-border);
		font-size: 13.5px;
		line-height: 1.45;
		color: var(--nv-text-3);
		text-decoration: none;
		transition:
			color var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease;
	}

	.ld-nav-link:hover {
		color: var(--nv-text);
	}

	.ld-nav-link[aria-current='location'] {
		border-left: 2px solid var(--nv-accent);
		padding-left: 11px;
		font-weight: 600;
		color: var(--nv-text);
	}

	@media (prefers-reduced-motion: reduce) {
		.ld-toc-chevron,
		.ld-prose :global(a),
		.ld-history-dl,
		.ld-nav-link {
			transition: none;
		}
	}

	@media print {
		.ld-shell {
			display: block;
			width: 100%;
			padding: 0;
		}

		.ld-rail,
		.ld-toc-mobile,
		.ld-controls {
			display: none !important;
		}

		.ld-head {
			border-bottom-color: currentColor;
		}

		.ld-title {
			font-size: 28px;
		}

		.ld-prose {
			font-size: 11pt;
		}

		.ld-prose :global(h2) {
			font-size: 15pt;
			break-after: avoid;
		}

		.ld-prose :global(tr) {
			break-inside: avoid;
		}

		.ld-prose :global(a) {
			text-decoration: none;
		}
	}
</style>
