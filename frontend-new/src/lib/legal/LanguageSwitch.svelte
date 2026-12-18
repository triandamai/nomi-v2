<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import type { LegalLang } from './links';

	type Props = { lang: LegalLang; hrefs: Record<LegalLang, string> };
	let { lang, hrefs }: Props = $props();
	const locale = $derived({ locale: lang });
</script>

<nav aria-label={m.legal_language({}, locale)} class="ls-group">
	{#each [{ value: 'id', label: m.legal_lang_id({}, locale) }, { value: 'en', label: m.legal_lang_en({}, locale) }] as option (option.value)}
		{@const current = option.value === lang}
		<a
			href={hrefs[option.value as LegalLang]}
			hreflang={option.value}
			aria-current={current ? 'page' : undefined}
			data-sveltekit-noscroll
			class="ls-item"
			data-current={current ? '' : undefined}
		>
			{option.label}
		</a>
	{/each}
</nav>

<style>
	.ls-group {
		display: inline-flex;
		align-items: center;
		width: fit-content;
		padding: 3px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-md);
		background: var(--nv-surface);
	}

	.ls-item {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-height: 28px;
		padding: 0 11px;
		border-radius: calc(var(--nv-r-md) - 3px);
		color: var(--nv-text-3);
		font-size: 13px;
		font-weight: 500;
		line-height: 1;
		text-decoration: none;
		white-space: nowrap;
		transition:
			background-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	.ls-item:hover {
		color: var(--nv-text);
	}

	.ls-item[data-current] {
		background: var(--nv-surface-2);
		color: var(--nv-text);
		font-weight: 600;
	}

	@media (prefers-reduced-motion: reduce) {
		.ls-item {
			transition: none;
		}
	}
</style>
