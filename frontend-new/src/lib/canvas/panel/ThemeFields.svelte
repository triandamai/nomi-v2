<script lang="ts">
	import Button from '$lib/ui/primitives/Button.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import { m } from '$lib/paraglide/messages';
	import type { Editing } from '../editing.svelte';
	import { CORNERS, fontIn, FONTS, hardToRead, ROLES } from '../theme';
	import StepField from './StepField.svelte';
	import { colourWord, roleWord } from './words';

	let { editing }: { editing: Editing } = $props();

	const theme = $derived(editing.themeNow);
	const colours = $derived(
		ROLES.flatMap((role) => {
			const colour = theme?.colours.find((one) => one.name === theme.names[role]);
			return colour ? [{ role, ...colour }] : [];
		}),
	);
	const unreadable = $derived(theme ? hardToRead(theme) : []);
	const corners = CORNERS.map((corner) => corner.value as string);
	const inPx = (value: string) => Number.parseFloat(value) * (value.trim().endsWith('px') ? 1 : 16);
	const corner = $derived.by(() => {
		const now = theme?.radius ? inPx(theme.radius.value) : 0;
		return corners.reduce((best, one) => (Math.abs(inPx(one) - now) < Math.abs(inPx(best) - now) ? one : best));
	});
	const fonts = (value: string | undefined) => [...(fontIn(value) ? [] : [{ value: '', label: m.canvas_font_now() }]), ...FONTS.map((font) => ({ value: font as string, label: font as string }))];
</script>

{#if theme}
	<div class="tf-colours">
		{#each colours as colour (colour.role)}
			<label class="tf-colour">
				<span>{roleWord(colour.role)}</span>
				<input type="color" value={colour.light} oninput={(event) => editing.setColour(colour.name, event.currentTarget.value)} />
			</label>
		{/each}
	</div>
	{#each unreadable as pair (`${pair.behind}-${pair.side}`)}
		<div class="tf-hard" role="status">
			<p>{pair.side === 'dark' ? m.canvas_hard_to_read_dark({ behind: colourWord(theme, pair.behind) }) : m.canvas_hard_to_read({ behind: colourWord(theme, pair.behind) })}</p>
			<Button size="sm" onclick={() => editing.setPair(pair.text, pair.side, pair.better)}>{m.canvas_fix()}</Button>
		</div>
	{/each}
	<section class="tf-group">
		{#if theme.radius}
			<StepField label={m.canvas_corners()} choices={corners} value={corner} say={(value) => `${inPx(value)} px`} onpick={(radius) => editing.setTheme({ radius })} />
		{/if}
		{#if theme.fonts.heading}
			<Select label={m.canvas_font_heading()} options={fonts(theme.fonts.heading.value)} value={fontIn(theme.fonts.heading.value) ?? ''} onchange={(font) => font && editing.setTheme({ heading: font })} />
		{/if}
		{#if theme.fonts.body}
			<Select label={m.canvas_font_body()} options={fonts(theme.fonts.body.value)} value={fontIn(theme.fonts.body.value) ?? ''} onchange={(font) => font && editing.setTheme({ body: font })} />
		{/if}
	</section>
{:else if editing.themeRead}
	<p class="tf-none">{m.canvas_no_theme()}</p>
{/if}

<style>
	.tf-colours,
	.tf-group {
		display: flex;
		flex-direction: column;
	}

	.tf-group {
		gap: 14px;
		padding-top: 16px;
		border-top: 1px solid var(--nv-border);
	}

	.tf-group:empty {
		display: none;
	}

	.tf-colour {
		display: flex;
		min-height: 40px;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-weight: 500;
		cursor: pointer;
	}

	.tf-colour input {
		width: 44px;
		height: 28px;
		flex-shrink: 0;
		padding: 0;
		overflow: hidden;
		border: 1px solid var(--nv-input-border);
		border-radius: var(--nv-r-sm);
		background: none;
		cursor: pointer;
		appearance: none;
	}

	.tf-colour input::-webkit-color-swatch-wrapper {
		padding: 0;
	}

	.tf-colour input::-webkit-color-swatch {
		border: 0;
	}

	.tf-colour input::-moz-color-swatch {
		border: 0;
	}

	.tf-colour input:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: 2px;
	}

	.tf-hard {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	.tf-hard p,
	.tf-none {
		margin: 0;
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		line-height: 1.5;
	}

	@media (pointer: coarse), (max-width: 768px) {
		.tf-colour {
			min-height: 48px;
		}

		.tf-colour input {
			width: 56px;
			height: 36px;
		}

		.tf-hard :global(.nv-btn) {
			min-height: 44px;
		}
	}
</style>
