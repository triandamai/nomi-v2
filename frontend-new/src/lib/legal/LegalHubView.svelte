<script lang="ts">
	import { ChevronRight, Download } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import LanguageSwitch from './LanguageSwitch.svelte';
	import OperatorCard from './OperatorCard.svelte';
	import { legalIcon } from './names';
	import type { LegalLang } from './links';

	type Doc = { slug: string; version: string; title: string; about: string; href: string; pdf: string };
	type Props = { lang: LegalLang; hrefs: Record<LegalLang, string>; documents: Doc[] | null };
	let { lang, hrefs, documents }: Props = $props();
	const locale = $derived({ locale: lang });
	const rows = $derived((documents ?? []).map((doc) => ({ ...doc, icon: legalIcon(doc.slug) })));
</script>

<div lang={lang} class="lh-shell">
	<header class="lh-head">
		<div class="lh-head-copy">
			<p class="lh-eyebrow">{m.legal_eyebrow({}, locale)}</p>
			<h1 class="lh-title">{m.legal_hub_title({}, locale)}</h1>
			<p class="lh-lead">
				<span class="lh-lead-desktop">{m.legal_hub_intro({}, locale)}</span>
				<span class="lh-lead-mobile">{m.legal_hub_intro_short({}, locale)}</span>
			</p>
		</div>
		<div class="lh-lang">
			<LanguageSwitch {lang} {hrefs} />
		</div>
	</header>

	{#if documents === null}
		<p role="alert" class="lh-alert">{m.legal_unavailable({}, locale)}</p>
	{:else}
		<ul class="lh-list">
			{#each rows as row (row.slug)}
				<li class="lh-row">
					<span class="lh-icon-tile" aria-hidden="true">
						<Icon icon={row.icon} size={18} />
					</span>
					<span class="lh-copy">
						<a href={row.href} class="lh-link">{row.title}</a>
						{#if row.about}
							<span class="lh-about">{row.about}</span>
						{/if}
					</span>
					<span class="lh-version">v{row.version}</span>
					<a href={row.pdf} download aria-label={m.legal_download_pdf_of({ title: row.title }, locale)} class="lh-pdf">
						<Icon icon={Download} size={15} />
					</a>
					<span class="lh-chevron" aria-hidden="true">
						<Icon icon={ChevronRight} size={15} />
					</span>
				</li>
			{/each}
		</ul>
	{/if}

	<OperatorCard {lang} />
</div>

<style>
	.lh-shell {
		width: var(--ps-column, min(980px, 100% - 40px));
		margin-inline: auto;
		padding-block: clamp(28px, 5vw, 56px) clamp(56px, 8vw, 104px);
		display: flex;
		flex-direction: column;
		gap: 28px;
	}

	.lh-head {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-end;
		justify-content: space-between;
		gap: 16px 24px;
	}

	.lh-head-copy {
		display: flex;
		min-width: 0;
		flex: 1 1 360px;
		flex-direction: column;
		gap: 10px;
	}

	.lh-eyebrow {
		margin: 0;
		font-family: var(--nm-mono);
		font-size: 11px;
		font-weight: 500;
		letter-spacing: 0.08em;
		text-transform: uppercase;
		color: var(--nv-text-3);
	}

	.lh-title {
		margin: 0;
		font-size: clamp(30px, 3.8vw, 42px);
		font-weight: 600;
		line-height: 1.08;
		letter-spacing: -0.03em;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.lh-lead {
		margin: 2px 0 0;
		max-width: 58ch;
		font-size: clamp(16px, 1.3vw, 17.5px);
		line-height: 1.55;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.lh-lead-mobile {
		display: none;
	}

	.lh-lang {
		flex-shrink: 0;
	}

	.lh-alert {
		margin: 0;
		padding: 14px 16px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		font-size: 14px;
		color: var(--nv-text-2);
	}

	.lh-list {
		display: flex;
		flex-direction: column;
		margin: 0;
		padding: 0;
		list-style: none;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		overflow: hidden;
	}

	.lh-row {
		position: relative;
		display: flex;
		align-items: center;
		gap: 14px;
		padding: 18px 20px;
		border-bottom: 1px solid var(--nv-border);
		transition: background-color var(--nv-dur-fast) ease;
	}

	.lh-row:last-child {
		border-bottom: 0;
	}

	.lh-row:hover {
		background: var(--nv-surface-hover);
	}

	.lh-icon-tile {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 38px;
		height: 38px;
		flex-shrink: 0;
		border-radius: var(--nv-r-md);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
	}

	.lh-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 3px;
	}

	.lh-link {
		font-size: 15.5px;
		font-weight: 600;
		line-height: 1.35;
		color: var(--nv-text);
		text-decoration: none;
	}

	.lh-link::after {
		content: '';
		position: absolute;
		inset: 0;
	}

	.lh-about {
		font-size: 13.5px;
		line-height: 1.5;
		color: var(--nv-text-3);
		display: -webkit-box;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}

	.lh-version {
		flex-shrink: 0;
		padding: 3px 8px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		font-family: var(--nm-mono);
		font-size: 11.5px;
		font-weight: 500;
		color: var(--nv-text-3);
	}

	.lh-pdf {
		position: relative;
		z-index: 1;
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

	.lh-pdf:hover {
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.lh-chevron {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-text-3);
	}

	@media (max-width: 640px) {
		.lh-lead-desktop {
			display: none;
		}

		.lh-lead-mobile {
			display: inline;
		}

		.lh-row {
			gap: 12px;
			min-height: 58px;
			padding: 14px 16px;
		}

		.lh-icon-tile {
			width: 34px;
			height: 34px;
		}

		.lh-link {
			font-size: 14.5px;
		}

		.lh-about,
		.lh-pdf {
			display: none;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.lh-row,
		.lh-pdf {
			transition: none;
		}
	}
</style>
