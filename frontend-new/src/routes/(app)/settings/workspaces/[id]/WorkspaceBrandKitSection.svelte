<script lang="ts">
	import { ChevronRight, ImagePlus, Palette } from '@lucide/svelte';
	import { untrack } from 'svelte';
	import { m } from '$lib/paraglide/messages';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Switch from '$lib/ui/primitives/Switch.svelte';
	import Textarea from '$lib/ui/primitives/Textarea.svelte';
	import ConfirmDialog from '$lib/ui/blocks/ConfirmDialog.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import SettingsGroup from '$lib/ui/blocks/SettingsGroup.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import {
		ALLOWED_LOGO_TYPES,
		BRAND_KIT_LIMITS,
		MAIN_PALETTE_FIELDS,
		MORE_PALETTE_FIELDS,
		brandKitLogoHref,
		buildBrandKitPayload,
		fillFromSite,
		formStateFromBrandKit,
		humanBrandKitError,
		paletteSwatches,
		validateBrandKitForm,
		validateLogoFile,
		withScheme,
		type BrandKit,
		type BrandKitFormErrors,
		type PaletteField,
		type SiteBrand,
	} from './brandKits';
	import BrandColor from './BrandColor.svelte';
	import BrandPreview from './BrandPreview.svelte';

	type Props = { orgId: string; canManage: boolean; initialKits: BrandKit[]; initialError?: string };
	let { orgId, canManage, initialKits, initialError = '' }: Props = $props();

	const base = $derived(`/settings/workspaces/${encodeURIComponent(orgId)}/brand-kits`);
	const kitUrl = (id: string) => `${base}/${encodeURIComponent(id)}`;

	let kits = $state(untrack(() => initialKits));
	let unloaded = $state(untrack(() => initialError));

	type Answer<T> = { ok: true; data: T } | { ok: false; message: string };
	async function ask<T>(url: string, init?: RequestInit): Promise<Answer<T>> {
		const response = await fetch(url, init).catch(() => null);
		if (!response) return { ok: false, message: humanBrandKitError(503) };
		const body = await response.json().catch(() => null);
		return response.ok ? { ok: true, data: body as T } : { ok: false, message: (body as { message?: string } | null)?.message || humanBrandKitError(response.status) };
	}
	const sendJson = (method: string, body: unknown): RequestInit => ({ method, headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) });

	function keep(next: BrandKit) {
		const others = kits.filter((kit) => kit.id !== next.id).map((kit) => (next.is_default ? { ...kit, is_default: false } : kit));
		kits = [...others, next].toSorted((a, b) => Number(b.is_default) - Number(a.is_default) || a.name.localeCompare(b.name));
	}

	async function reload() {
		const answer = await ask<{ brand_kits?: BrandKit[] }>(base);
		unloaded = answer.ok ? '' : answer.message;
		if (answer.ok) kits = answer.data.brand_kits ?? [];
	}

	let open = $state(false);
	let editing = $state<BrandKit | null>(null);
	let form = $state(formStateFromBrandKit(null));
	let errors = $state<BrandKitFormErrors>({});
	let more = $state(false);
	let reading = $state(false);
	let filled = $state(false);
	let failed = $state<string>();
	let saving = $state(false);
	let logo = $state<{ file: File; preview: string } | null>(null);
	let logoError = $state<string>();
	let picker: HTMLInputElement | undefined = $state();
	const logoSrc = $derived(logo?.preview ?? brandKitLogoHref(orgId, editing?.logo_url));

	function dropLogo() {
		if (logo) URL.revokeObjectURL(logo.preview);
		logo = null;
		logoError = undefined;
	}

	function edit(kit: BrandKit | null) {
		editing = kit;
		form = { ...formStateFromBrandKit(kit), ...(kits.length === 0 && { isDefault: true }) };
		errors = {};
		failed = undefined;
		more = false;
		reading = false;
		filled = false;
		dropLogo();
		open = true;
	}

	function close() {
		if (saving) return;
		open = false;
		dropLogo();
	}

	function pickLogo(file: File) {
		dropLogo();
		logoError = validateLogoFile(file) ?? undefined;
		if (!logoError) logo = { file, preview: URL.createObjectURL(file) };
	}

	async function readSite() {
		const kit = editing;
		form.sourceUrl = withScheme(form.sourceUrl);
		errors.sourceUrl = validateBrandKitForm(form).sourceUrl;
		filled = false;
		if (errors.sourceUrl) return;
		reading = true;
		const read = await ask<SiteBrand>(`${base}/read-site`, sendJson('POST', { url: form.sourceUrl }));
		if (!open || editing !== kit) return;
		reading = false;
		if (!read.ok) return void (errors.sourceUrl = read.message);
		form = fillFromSite(form, read.data);
		filled = true;
	}

	async function save() {
		form.sourceUrl = withScheme(form.sourceUrl);
		errors = validateBrandKitForm(form);
		failed = undefined;
		if (Object.keys(errors).length) {
			more ||= Boolean(errors.radiiInput || errors.dosAndDonts || errors.palette);
			return;
		}
		saving = true;
		const saved = await ask<BrandKit>(editing ? kitUrl(editing.id) : base, sendJson(editing ? 'PUT' : 'POST', buildBrandKitPayload(form)));
		if (saved.ok) {
			editing = saved.data;
			keep(saved.data);
			if (logo) {
				const sent = await ask<{ kit?: BrandKit }>(`${kitUrl(saved.data.id)}/logo`, { method: 'POST', headers: { 'Content-Type': logo.file.type }, body: logo.file });
				if (sent.ok && sent.data.kit) keep(sent.data.kit);
				logoError = sent.ok ? undefined : sent.message;
			}
		} else {
			failed = saved.message;
		}
		saving = false;
		if (saved.ok && !logoError) {
			toasts.show({ kind: 'success', title: m.brand_kit_saved({ name: saved.data.name }) });
			close();
		}
	}

	let choosing = $state<string | null>(null);
	async function use(kit: BrandKit) {
		choosing = kit.id;
		const answer = await ask<BrandKit>(kitUrl(kit.id), sendJson('PUT', { is_default: true }));
		choosing = null;
		if (answer.ok) keep(answer.data);
		else toasts.show({ kind: 'error', title: answer.message });
	}

	let removing = $state<BrandKit | null>(null);
	let removeError = $state<string>();
	let gone = $state(false);
	async function remove() {
		if (!removing) return;
		const { id } = removing;
		gone = true;
		const answer = await ask<unknown>(kitUrl(id), { method: 'DELETE' });
		gone = false;
		if (!answer.ok) return void (removeError = answer.message);
		kits = kits.filter((kit) => kit.id !== id);
		removing = null;
	}

	const fontsOf = (kit: BrandKit) => [...new Set([kit.typography?.heading, kit.typography?.body, kit.typography?.mono].filter(Boolean))].join(', ') || m.brand_kit_default_fonts();
</script>

{#if unloaded}
	<StateBanner kind="error" title={m.brand_kit_unloaded()} detail={unloaded} actionLabel={m.action_retry()} onAction={reload} />
{:else}
	<SettingsGroup title={m.brand_kits()} note={kits.length ? undefined : canManage ? m.brand_kit_none() : m.brand_kit_none_member()}>
		{#snippet action()}{#if canManage}<Button size="sm" onclick={() => edit(null)}>{m.brand_kit_new()}</Button>{/if}{/snippet}
		{#each kits as kit (kit.id)}
			{@const src = brandKitLogoHref(orgId, kit.logo_url)}
			<SettingRow title={kit.name} hint={fontsOf(kit)}>
				{#snippet media()}<span class="bk-logo">{#if src}<img {src} alt="" />{:else}<Icon icon={Palette} size={18} />{/if}</span>{/snippet}
				{#snippet control()}
					<span class="bk-colors" aria-hidden="true">{#each paletteSwatches(kit.palette) as hex, index (index)}<i style:background={hex}></i>{/each}</span>
					{#if kit.is_default}<span class="bk-quiet">{m.brand_kit_in_use()}</span>{:else if canManage}<Button size="sm" loading={choosing === kit.id} ariaLabel="{m.gen_ui_use()}: {kit.name}" onclick={() => use(kit)}>{m.gen_ui_use()}</Button>{/if}
					{#if canManage}
						<Button size="sm" variant="ghost" ariaLabel="{m.gen_ui_edit()}: {kit.name}" onclick={() => edit(kit)}>{m.gen_ui_edit()}</Button>
						<Button size="sm" variant="ghost" ariaLabel="{m.gen_ui_remove()}: {kit.name}" onclick={() => ((removeError = undefined), (removing = kit))}>{m.gen_ui_remove()}</Button>
					{/if}
				{/snippet}
			</SettingRow>
		{/each}
	</SettingsGroup>
{/if}

{#snippet palette(fields: readonly PaletteField[])}
	<div class="bk-palette">{#each fields as field (field.key)}<BrandColor label={field.label()} bind:value={form.palette[field.key]} />{/each}</div>
{/snippet}

<Dialog {open} title={editing?.name ?? m.brand_kit_new()} size="md" onclose={close}>
	<form
		id="brand-kit-form"
		class="bk-form"
		novalidate
		onsubmit={(event) => {
			event.preventDefault();
			void save();
		}}
	>
		{#if failed}<p class="bk-failed" role="alert">{failed}</p>{/if}
		<div class="bk-who">
			<button type="button" class="bk-pick" aria-label={logoSrc ? m.brand_kit_logo_change() : m.brand_kit_logo_add()} title={m.brand_kit_logo_hint()} onclick={() => picker?.click()}>
				{#if logoSrc}<img src={logoSrc} alt="" />{:else}<Icon icon={ImagePlus} size={20} /><span>{m.brand_kit_logo()}</span>{/if}
			</button>
			<Input label={m.brand_kit_name()} placeholder="Kedai Senja" maxlength={BRAND_KIT_LIMITS.maxNameChars} bind:value={form.name} error={errors.name} />
			<input
				bind:this={picker}
				type="file"
				accept={ALLOWED_LOGO_TYPES.join(',')}
				hidden
				onchange={(event) => {
					const file = event.currentTarget.files?.[0];
					event.currentTarget.value = '';
					if (file) pickLogo(file);
				}}
			/>
		</div>
		{#if logoError}<p class="bk-failed" role="alert">{logoError}</p>{/if}
		<div class="bk-site">
			<Input label={m.brand_kit_site()} inputmode="url" placeholder="kedaisenja.id" maxlength={BRAND_KIT_LIMITS.maxSourceUrlChars} bind:value={form.sourceUrl} error={errors.sourceUrl} helper={filled ? m.brand_kit_site_filled() : undefined} />
			<Button loading={reading} disabled={!form.sourceUrl.trim()} onclick={() => void readSite()}>{m.brand_kit_site_fill()}</Button>
		</div>
		<BrandPreview {form} logo={logoSrc} />
		<fieldset>
			<legend>{m.brand_kit_colors()}</legend>
			{@render palette(MAIN_PALETTE_FIELDS)}
			{#if errors.palette}<p class="bk-failed" role="alert">{errors.palette}</p>{/if}
		</fieldset>
		<div class="bk-pair">
			<Input label={m.brand_kit_heading_font()} placeholder="Plus Jakarta Sans" maxlength={BRAND_KIT_LIMITS.maxFontChars} bind:value={form.headingFont} error={errors.typography} />
			<Input label={m.brand_kit_body_font()} placeholder="Inter" maxlength={BRAND_KIT_LIMITS.maxFontChars} bind:value={form.bodyFont} />
		</div>
		<Textarea label={m.brand_kit_tone()} rows={2} maxlength={BRAND_KIT_LIMITS.maxToneChars} placeholder={m.brand_kit_tone_example()} bind:value={form.toneNotes} error={errors.toneNotes} />
		<details bind:open={more}>
			<summary><Icon icon={ChevronRight} size={16} />{m.brand_kit_more()}</summary>
			<div class="bk-more">
				{@render palette(MORE_PALETTE_FIELDS)}
				<div class="bk-pair">
					<Input label={m.brand_kit_mono_font()} placeholder="JetBrains Mono" maxlength={BRAND_KIT_LIMITS.maxFontChars} bind:value={form.monoFont} />
					<Input label={m.brand_kit_radius()} placeholder="12" inputmode="numeric" bind:value={form.radiiInput} error={errors.radiiInput} />
				</div>
				<Textarea label={m.brand_kit_rules()} rows={2} maxlength={BRAND_KIT_LIMITS.maxDosAndDontsChars} placeholder={m.brand_kit_rules_example()} bind:value={form.dosAndDonts} error={errors.dosAndDonts} />
			</div>
		</details>
		<div class="bk-line bk-between"><span>{m.brand_kit_use_by_default()}</span><Switch label={m.brand_kit_use_by_default()} bind:checked={form.isDefault} /></div>
	</form>
	{#snippet footer()}
		<Button disabled={saving} onclick={close}>{m.action_cancel()}</Button>
		<Button variant="primary" type="submit" form="brand-kit-form" loading={saving} disabled={!form.name.trim()}>{m.gen_ui_save()}</Button>
	{/snippet}
</Dialog>

<ConfirmDialog
	open={removing !== null}
	title={m.brand_kit_remove_title({ name: removing?.name ?? '' })}
	body={m.brand_kit_remove_body()}
	confirm={m.gen_ui_remove()}
	danger
	busy={gone}
	error={removeError}
	onconfirm={remove}
	onclose={() => (removing = null)}
/>

<style>
	.bk-logo {
		display: inline-flex;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		overflow: hidden;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-sm);
		color: var(--nv-text-2);
	}

	.bk-logo img {
		width: 100%;
		height: 100%;
		object-fit: contain;
	}

	.bk-colors {
		display: inline-flex;
	}

	.bk-colors i {
		width: 16px;
		height: 16px;
		margin-inline-start: -4px;
		border: 1px solid var(--nv-border-strong);
		border-radius: 50%;
	}

	.bk-quiet {
		font-size: 12.5px;
		color: var(--nv-text-3);
	}

	.bk-form {
		display: flex;
		flex-direction: column;
		gap: 16px;
		font-size: 13px;
		color: var(--nv-text);
	}

	.bk-line {
		display: flex;
		align-items: center;
		gap: 12px;
	}

	.bk-between {
		justify-content: space-between;
	}

	fieldset {
		margin: 0;
		padding: 0;
		border: 0;
	}

	legend {
		padding: 0 0 8px;
		font-size: 12.5px;
		color: var(--nv-text-2);
	}

	.bk-palette,
	.bk-pair {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 12px;
	}

	.bk-pair {
		grid-template-columns: repeat(2, minmax(0, 1fr));
	}

	.bk-who,
	.bk-site {
		display: grid;
		grid-template-columns: auto minmax(0, 1fr);
		align-items: start;
		gap: 12px;
	}

	.bk-site {
		grid-template-columns: minmax(0, 1fr) auto;
		gap: 8px;
	}

	.bk-site > :global(.nv-btn) {
		margin-top: 23px;
	}

	.bk-pick {
		display: flex;
		width: 60px;
		height: 60px;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 2px;
		overflow: hidden;
		padding: 0;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-md);
		background: var(--nv-surface-2);
		font-size: 11px;
		color: var(--nv-text-2);
		cursor: pointer;
	}

	.bk-pick:hover {
		color: var(--nv-text);
	}

	.bk-pick:focus-visible,
	summary:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: 2px;
	}

	.bk-pick img {
		width: 100%;
		height: 100%;
		object-fit: contain;
	}

	summary {
		display: inline-flex;
		min-height: 32px;
		align-items: center;
		gap: 6px;
		border-radius: var(--nv-r-sm);
		list-style: none;
		color: var(--nv-text-2);
		cursor: pointer;
	}

	summary::-webkit-details-marker {
		display: none;
	}

	summary > :global(:first-child) {
		transition: transform var(--nv-dur-fast) ease;
	}

	details[open] > summary > :global(:first-child) {
		transform: rotate(90deg);
	}

	@media (max-width: 640px) {
		.bk-pick {
			width: 66px;
			height: 66px;
		}

		.bk-site > :global(.nv-btn) {
			min-height: 44px;
		}
	}

	.bk-more {
		display: flex;
		flex-direction: column;
		gap: 16px;
		padding-top: 12px;
	}

	.bk-failed {
		margin: 0;
		color: var(--nv-danger);
	}
</style>
