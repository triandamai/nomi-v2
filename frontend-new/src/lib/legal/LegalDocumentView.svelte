<script lang="ts" module>
	export type LegalLinkItem = { href: string; label: string; current?: boolean };
	export type LegalHistoryRow = { version: string; effective: string | null; material: boolean; current: boolean; shown: boolean; href: string; pdf: string };
</script>

<script lang="ts">
	import { ChevronDown, Download, History, Info, List } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import PageToc from '$lib/ds/settings/PageToc.svelte';
	import LanguageSwitch from './LanguageSwitch.svelte';
	import OperatorCard from './OperatorCard.svelte';
	import PdfLink from './PdfLink.svelte';
	import type { LegalLang } from './links';

	// Legal / Document (PiBXC dark, qztwV light; phone aDkvW, Bau7V): one document on the landing's
	// own chrome. Desktop: On this page (232, the section in view marked) · the article (720) · every
	// legal document (232), 56 apart, under 96. The header: LEGAL · VERSI x in mono, the title at 52,
	// the summary at 17, the dates and "Riwayat versi" (to the version history at the foot), then the
	// language and Unduh PDF; the notice that the Indonesian text binds; the sections at 16 / 1.6
	// under 24 headings; the version history (each published version, its date, page and PDF); the
	// operator. An older version says so over the notice, with the version in effect a click away.
	// The text, versions and dates are the backend's, edited in Admin.
	// A phone stacks it: the title at 36, the PDF the column's width, On this page folded, headings at 18.
	// Narrower desktops drop the documents column first (under 1280), then On this page (under 1024).
	// Printing (the PDFs) keeps the header, the notice, the text and the operator.
	type Props = {
		lang: LegalLang;
		title: string;
		summary: string;
		version: string;
		/** As the language writes them; null when the backend has none. */
		effective: string | null;
		updated: string | null;
		/** The document's sanitised HTML, its h2s anchored. */
		html: string;
		toc: { id: string; label: string }[];
		pdf: string;
		hrefs: Record<LegalLang, string>;
		documents: LegalLinkItem[];
		/** Every published version, newest first. */
		history?: LegalHistoryRow[];
		/** This is an older version: where the one in effect is. */
		older?: { currentHref: string } | null;
	};
	let { lang, title, summary, version, effective, updated, html, toc, pdf, hrefs, documents, history = [], older = null }: Props = $props();
	const HISTORY = 'riwayat-versi';
	const locale = $derived({ locale: lang });

	const sections = $derived(toc.map((item) => ({ href: `#${item.id}`, label: item.label })));
	let active = $state<string | undefined>(undefined);
	let article: HTMLElement | undefined = $state();

	// The section in view: the last heading whose top has passed 120 under the window's top.
	function follow() {
		if (!article) return;
		const passed = [...article.querySelectorAll<HTMLElement>('h2[id]')].filter((heading) => heading.getBoundingClientRect().top <= 120);
		active = `#${(passed.at(-1) ?? article.querySelector<HTMLElement>('h2[id]'))?.id ?? ''}`;
	}
	$effect(() => {
		void html;
		follow();
	});
</script>

<svelte:window onscroll={follow} />

<div class="legal-doc flex justify-center gap-14 px-4 pt-6 pb-10 md:px-12 md:pt-16 md:pb-32">
	<aside class="toc sticky top-20 hidden w-58 shrink-0 self-start pt-1.5 lg:block">
		<PageToc label={m.legal_on_page({}, locale)} links={sections} active={active ?? sections[0]?.href} />
	</aside>

	<article bind:this={article} lang={lang} class="flex max-w-180 min-w-0 flex-1 flex-col gap-6 md:gap-8">
		<header class="flex flex-col gap-2 md:gap-2.5">
			<p class="font-mono text-label tracking-label text-text-3 uppercase">{m.legal_eyebrow_version({ version }, locale)}</p>
			<h1 class="title font-medium text-text">{title}</h1>
			<p class="lead text-text-2">{summary}</p>
			<p class="flex flex-wrap items-center gap-x-2 text-caption text-text-3 md:pt-1.5">
				{#if effective}<span>{m.legal_effective({ date: effective }, locale)}</span>{/if}
				{#if effective && updated}<span aria-hidden="true">·</span>{/if}
				{#if updated}<span>{m.legal_updated({ date: updated }, locale)}</span>{/if}
				{#if history.length > 0}
					<span aria-hidden="true" class="max-md:hidden">·</span>
					<a href="#{HISTORY}" class="controls rounded-xs text-text-2 outline-offset-2 hover:text-text max-md:hidden">{m.legal_history({}, locale)}</a>
				{/if}
			</p>
			<div class="controls flex flex-wrap items-center gap-3 pt-1 md:pt-2">
				<LanguageSwitch {lang} {hrefs} />
				<span class="hidden md:inline-flex"><PdfLink href={pdf} label={m.legal_download_pdf({}, locale)} /></span>
			</div>
		</header>

		<div class="controls md:hidden"><PdfLink href={pdf} label={m.legal_download_pdf({}, locale)} phone /></div>

		<details class="toc-phone group rounded-sm bg-surface outline -outline-offset-1 outline-border lg:hidden">
			<summary class="flex h-11 cursor-pointer list-none items-center gap-2.5 px-3.5 text-ui text-text-2 outline-offset-2 focus-visible:outline-2 focus-visible:outline-focus">
				<span class="inline-flex text-text-3"><Icon icon={List} size={14} /></span>
				<span class="min-w-0 flex-1">{m.legal_on_page_count({ count: String(toc.length) }, locale)}</span>
				<span class="inline-flex text-text-3 transition-transform group-open:rotate-180 motion-reduce:transition-none"><Icon icon={ChevronDown} size={14} /></span>
			</summary>
			<ul class="flex flex-col border-t border-border px-3.5 py-2">
				{#each sections as section (section.href)}
					<li><a href={section.href} class="flex min-h-11 items-center text-ui text-text-2 hover:text-text">{section.label}</a></li>
				{/each}
			</ul>
		</details>

		{#if older}
			<p class="flex flex-wrap items-center gap-x-2.5 gap-y-1 rounded-md bg-warning-bg px-3.5 py-3 text-ui text-text">
				<span class="inline-flex shrink-0 text-warning"><Icon icon={History} size={14} /></span>
				<span>{m.legal_older_notice({ version }, locale)}</span>
				<a href={older.currentHref} class="controls font-medium underline underline-offset-2">{m.legal_older_current({}, locale)}</a>
			</p>
		{/if}

		<p class="flex items-center gap-2.5 rounded-md bg-surface px-3.5 py-3 text-ui text-text-2 outline -outline-offset-1 outline-border">
			<span class="inline-flex shrink-0 text-text-3"><Icon icon={Info} size={14} /></span>
			<span>{m.legal_binding_notice({}, locale)}</span>
		</p>

		<div class="prose text-text-2">
			<!-- eslint-disable-next-line svelte/no-at-html-tags -- sanitised on the server (renderMarkdown) -->
			{@html html}
		</div>

		{#if history.length > 0}
			<section id={HISTORY} aria-labelledby="{HISTORY}-title" class="controls flex scroll-mt-6 flex-col gap-3">
				<h2 id="{HISTORY}-title" class="font-mono text-label tracking-label text-text-3 uppercase">{m.legal_history({}, locale)}</h2>
				<ul class="flex flex-col border-t border-border">
					{#each history as row (row.version)}
						<li class="flex items-center gap-3 border-b border-border pt-2.75 pb-2.5 text-ui">
							<span class="min-w-0 flex-1">
								{#if row.shown}
									<span class="font-medium text-text">{m.legal_history_version({ version: row.version }, locale)}</span>
								{:else}
									<a href={row.href} class="font-medium text-text underline underline-offset-2 outline-offset-2">{m.legal_history_version({ version: row.version }, locale)}</a>
								{/if}
								{#if row.effective}<span class="text-text-3"> · {m.legal_effective({ date: row.effective }, locale)}</span>{/if}
								{#if row.current}<span class="text-text-3"> · {m.legal_history_current({}, locale)}</span>{/if}
								{#if row.material}<span class="text-text-3"> · {m.legal_history_material({}, locale)}</span>{/if}
							</span>
							<a href={row.pdf} download aria-label={m.legal_download_pdf_of({ title: `${title} ${row.version}` }, locale)} class="inline-flex shrink-0 rounded-xs text-text-3 outline-offset-2 hover:text-text focus-visible:outline-2 focus-visible:outline-focus">
								<Icon icon={Download} size={14} />
							</a>
						</li>
					{/each}
				</ul>
			</section>
		{/if}

		<OperatorCard {lang} />
	</article>

	<aside class="docs sticky top-20 hidden w-58 shrink-0 self-start pt-1.5 xl:block">
		<PageToc label={m.legal_documents({}, locale)} links={documents} active={documents.find((doc) => doc.current)?.href} />
	</aside>
</div>

<style>
	/* The marketing page's type (Legal / Document): no app token has these sizes (AGENTS.md §9). */
	.title {
		font-size: 36px;
		line-height: 1.1;
		letter-spacing: -1.2px;
	}
	.lead {
		font-size: 16px;
		line-height: 1.5;
	}
	.prose {
		font-size: 15px;
		line-height: 1.65;
	}
	@media (min-width: 768px) {
		.title {
			font-size: 52px;
			line-height: 1.05;
			letter-spacing: -2px;
		}
		.lead {
			font-size: 17px;
		}
		.prose {
			font-size: 16px;
			line-height: 1.6;
		}
	}

	.prose :global(h2) {
		margin: 24px 0 10px;
		font-size: 18px;
		line-height: 1.3;
		font-weight: 500;
		color: var(--nm-text);
		scroll-margin-top: 24px;
	}
	.prose :global(h3) {
		margin: 20px 0 8px;
		font-size: 16px;
		line-height: 1.35;
		font-weight: 500;
		color: var(--nm-text);
	}
	.prose :global(:first-child) {
		margin-top: 0;
	}
	.prose :global(p),
	.prose :global(ul),
	.prose :global(ol),
	.prose :global(blockquote),
	.prose :global(table) {
		margin: 0 0 12px;
	}
	.prose :global(ul),
	.prose :global(ol) {
		padding-left: 20px;
	}
	.prose :global(ul) {
		list-style: disc;
	}
	.prose :global(ol) {
		list-style: decimal;
	}
	.prose :global(li + li) {
		margin-top: 4px;
	}
	.prose :global(strong) {
		font-weight: 600;
		color: var(--nm-text);
	}
	.prose :global(a) {
		color: var(--nm-text);
		font-weight: 500;
		text-decoration: underline;
		text-underline-offset: 2px;
		border-radius: 2px;
	}
	.prose :global(a:focus-visible) {
		outline: 2px solid var(--nm-focus);
		outline-offset: 2px;
	}
	.prose :global(blockquote) {
		padding: 12px 14px;
		border-radius: var(--nm-radius-md);
		background: var(--nm-surface);
		outline: 1px solid var(--nm-border);
		outline-offset: -1px;
		font-size: 13px;
		line-height: 1.5;
	}
	.prose :global(blockquote p:last-child) {
		margin: 0;
	}
	.prose :global(code) {
		font-family: var(--nm-mono);
		font-size: 0.875em;
	}
	.prose :global(hr) {
		margin: 24px 0;
		border: 0;
		border-top: 1px solid var(--nm-border);
	}

	/* Tables (Section / 2 → Table): a top stroke, each row over a bottom stroke, [11,0], 16 apart; the
	   first column 160 wide in text-3, the rest in the text colour, at 13. A phone (EWi9C) stacks
	   each row: the first cell at 12 over the rest, [10,0]; a wider table names each value's column. */
	.prose :global(table) {
		width: 100%;
		border-collapse: collapse;
		border-top: 1px solid var(--nm-border);
		font-size: 13px;
		line-height: 17px;
	}
	.prose :global(thead) {
		display: none;
	}
	.prose :global(tr) {
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: 10px 0 9px;
		border-bottom: 1px solid var(--nm-border);
	}
	.prose :global(td) {
		color: var(--nm-text);
		text-align: left;
	}
	.prose :global(td:first-child) {
		font-size: 12px;
		line-height: 16px;
		color: var(--nm-text-3);
	}
	.prose :global(tr:has(td:nth-child(3)) td:not(:first-child)::before) {
		content: attr(data-label) ': ';
		color: var(--nm-text-3);
	}
	@media (min-width: 768px) {
		.prose :global(h2) {
			margin: 32px 0 12px;
			font-size: 24px;
			line-height: 1.3;
			letter-spacing: -0.6px;
		}
		.prose :global(h3) {
			margin-top: 24px;
		}
		.prose :global(thead) {
			display: table-header-group;
		}
		.prose :global(tr) {
			display: table-row;
			padding: 0;
		}
		.prose :global(th),
		.prose :global(td) {
			padding: 11px 16px 10px 0;
			vertical-align: top;
			text-align: left;
		}
		.prose :global(th) {
			font-family: var(--nm-mono);
			font-size: 11px;
			font-weight: 400;
			letter-spacing: 0.6px;
			text-transform: uppercase;
			color: var(--nm-text-3);
			border-bottom: 1px solid var(--nm-border);
		}
		.prose :global(td:first-child) {
			width: 160px;
			font-size: 13px;
			line-height: 17px;
		}
		.prose :global(tr:has(td:nth-child(3)) td:first-child) {
			width: auto;
		}
		.prose :global(tr:has(td:nth-child(3)) td:not(:first-child)::before) {
			content: none;
		}
	}

	.toc-phone summary::-webkit-details-marker {
		display: none;
	}

	@media print {
		.legal-doc {
			display: block;
			padding: 0;
		}
		.toc,
		.docs,
		.toc-phone,
		.controls {
			display: none !important;
		}
		.title {
			font-size: 32px;
			letter-spacing: -1px;
		}
		.prose {
			font-size: 11pt;
		}
		.prose :global(h2) {
			font-size: 16pt;
			break-after: avoid;
		}
		.prose :global(tr) {
			break-inside: avoid;
		}
		.prose :global(a) {
			text-decoration: none;
		}
	}
</style>
