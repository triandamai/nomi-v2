<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import { DEFAULT_BRAND_KIT_PALETTE, PALETTE_FIELDS, inkOn, parseRadiusInput, validateHex, type BrandKitFormState } from './brandKits';

	let { form, logo }: { form: BrandKitFormState; logo: string | null } = $props();

	const TYPING_MS = 500;
	const colors = $derived(Object.fromEntries(PALETTE_FIELDS.map(({ key }) => [key, validateHex(form.palette[key]) ?? DEFAULT_BRAND_KIT_PALETTE[key]])));
	const radius = $derived(parseRadiusInput(form.radiiInput).value ?? 0);
	const family = (font: string) => (/^[A-Za-z0-9 -]+$/.test(font.trim()) ? `'${font.trim()}', sans-serif` : undefined);

	let sheets = $state<string[]>([]);
	$effect(() => {
		const fonts = [...new Set([form.headingFont, form.bodyFont].filter(family).map((font) => font.trim()))];
		const wait = setTimeout(() => (sheets = fonts.map((font) => `https://fonts.googleapis.com/css2?family=${encodeURIComponent(font)}&display=swap`)), TYPING_MS);
		return () => clearTimeout(wait);
	});
</script>

<svelte:head>{#each sheets as href (href)}<link rel="stylesheet" {href} />{/each}</svelte:head>

<figure
	aria-label={m.brand_kit_preview()}
	style:--bp-bg={colors.bg}
	style:--bp-surface={colors.surface}
	style:--bp-ink={colors.ink}
	style:--bp-muted={colors.muted}
	style:--bp-accent={colors.accent}
	style:--bp-on-accent={inkOn(colors.accent)}
	style:--bp-border={colors.border}
	style:--bp-radius="{radius}px"
	style:font-family={family(form.bodyFont)}
>
	<header>
		{#if logo}<img src={logo} alt="" />{/if}
		<span style:font-family={family(form.headingFont)}>{form.name.trim() || 'Kedai Senja'}</span>
	</header>
	<div class="bp-card">
		<div>
			<strong style:font-family={family(form.headingFont)}>{m.brand_kit_preview_title()}</strong>
			<p>{m.brand_kit_preview_line()}</p>
		</div>
		<span class="bp-button">{m.brand_kit_preview_button()}</span>
	</div>
</figure>

<style>
	figure {
		display: flex;
		margin: 0;
		flex-direction: column;
		gap: 16px;
		padding: 16px;
		border-radius: var(--nv-r-md);
		background: var(--bp-bg);
		box-shadow: inset 0 0 0 1px color-mix(in oklch, var(--nv-text) 12%, transparent);
		color: var(--bp-ink);
		transition: background-color var(--nv-dur-fast) ease;
	}

	header {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 8px;
		font-size: 14px;
		font-weight: 600;
	}

	header span {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	img {
		max-width: 72px;
		height: 24px;
		object-fit: contain;
	}

	.bp-card {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px 16px;
		padding: 16px;
		border: 1px solid var(--bp-border);
		border-radius: var(--bp-radius);
		background: var(--bp-surface);
	}

	strong {
		font-size: 20px;
		font-weight: 600;
		line-height: 1.25;
	}

	p {
		margin: 2px 0 0;
		font-size: 13px;
		color: var(--bp-muted);
	}

	.bp-button {
		padding: 8px 14px;
		border-radius: var(--bp-radius);
		background: var(--bp-accent);
		font-size: 13px;
		font-weight: 600;
		color: var(--bp-on-accent);
	}
</style>
