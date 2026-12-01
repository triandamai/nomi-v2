<script lang="ts">
	import { ChevronRight, Download } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import LanguageSwitch from './LanguageSwitch.svelte';
	import OperatorCard from './OperatorCard.svelte';
	import { legalIcon } from './names';
	import type { LegalLang } from './links';

	// Legal / Hub (x9WKt dark, Q6wBL light; phone MWttO, wI0CQ): every legal document on the landing's
	// chrome. A 720 column under 96: LEGAL, the title at 52, the line at 17; then the documents between
	// strokes, each its glyph (18, text-3), name (15 / 500) and what it covers (13, text-3), its version
	// in mono, its PDF and a chevron, [16,0], 14 apart; then the operator. A phone puts the language
	// switch under the shorter line, and the documents in a card of 52 rows (glyph in text-2, the name
	// at 13), without what each covers or its PDF (each document's page has it). The documents, their
	// names and lines are the backend's (edited in Admin); `null` when they couldn't be loaded.
	type Doc = { slug: string; version: string; title: string; about: string; href: string; pdf: string };
	type Props = { lang: LegalLang; hrefs: Record<LegalLang, string>; documents: Doc[] | null };
	let { lang, hrefs, documents }: Props = $props();
	const locale = $derived({ locale: lang });
	const rows = $derived((documents ?? []).map((doc) => ({ ...doc, icon: legalIcon(doc.slug) })));
</script>

<div lang={lang} class="flex justify-center px-4 pt-6 pb-10 md:px-12 md:pt-24 md:pb-40">
	<div class="flex max-w-180 min-w-0 flex-1 flex-col gap-6 md:gap-8">
		<header class="flex flex-col gap-2 md:gap-2.5">
			<p class="font-mono text-label tracking-label text-text-3 uppercase">{m.legal_eyebrow({}, locale)}</p>
			<h1 class="title font-medium text-text">{m.legal_hub_title({}, locale)}</h1>
			<p class="lead text-text-2"><span class="hidden md:inline">{m.legal_hub_intro({}, locale)}</span><span class="md:hidden">{m.legal_hub_intro_short({}, locale)}</span></p>
			<div class="pt-1 md:hidden"><LanguageSwitch {lang} {hrefs} /></div>
		</header>

		{#if documents === null}
			<p role="alert" class="rounded-md bg-surface px-3.5 py-3 text-ui text-text-2 outline -outline-offset-1 outline-border">{m.legal_unavailable({}, locale)}</p>
		{:else}
		<ul class="flex flex-col rounded-xl bg-surface outline -outline-offset-1 outline-border md:rounded-none md:border-t md:border-border md:bg-transparent md:outline-0">
			{#each rows as row, index (row.slug)}
				<li class={['relative flex h-13 items-center gap-3 px-3.5 md:h-auto md:gap-3.5 md:px-0 md:pt-4 md:pb-3.75', index < rows.length - 1 ? 'border-b border-border' : 'md:border-b md:border-border']}>
					<span class="inline-flex shrink-0 text-text-2 md:text-text-3"><Icon icon={row.icon} size={18} /></span>
					<span class="flex min-w-0 flex-1 flex-col gap-0.5">
						<a href={row.href} class="text-ui text-text outline-offset-2 after:absolute after:inset-0 focus-visible:outline-2 focus-visible:outline-focus md:text-body md:font-medium">{row.title}</a>
						<span class="hidden text-ui text-text-3 md:line-clamp-2">{row.about}</span>
					</span>
					<span class="shrink-0 font-mono text-label text-text-3">v{row.version}</span>
					<a href={row.pdf} download aria-label={m.legal_download_pdf_of({ title: row.title }, locale)} class="relative z-10 hidden shrink-0 rounded-xs text-text-3 outline-offset-2 hover:text-text focus-visible:outline-2 focus-visible:outline-focus md:inline-flex">
						<Icon icon={Download} size={14} />
					</a>
					<span class="inline-flex shrink-0 text-text-3"><Icon icon={ChevronRight} size={14} /></span>
				</li>
			{/each}
		</ul>
		{/if}

		<OperatorCard {lang} />
	</div>
</div>

<style>
	/* The marketing page's type (Legal / Hub): no app token has these sizes. */
	.title {
		font-size: 36px;
		line-height: 1.1;
		letter-spacing: -1.2px;
	}
	.lead {
		font-size: 16px;
		line-height: 1.5;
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
	}
</style>
