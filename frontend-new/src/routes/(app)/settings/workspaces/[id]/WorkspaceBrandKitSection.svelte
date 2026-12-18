<script lang="ts">
	import '$lib/ui/tokens.css';
	import { ImagePlus, Palette, Pencil, Plus, Star, Trash2, Upload } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Card from '$lib/ui/primitives/Card.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import Switch from '$lib/ui/primitives/Switch.svelte';
	import Textarea from '$lib/ui/primitives/Textarea.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import {
		BRAND_KIT_LIMITS,
		PALETTE_FIELDS,
		brandKitLogoHref,
		buildBrandKitPayload,
		formStateFromBrandKit,
		humanBrandKitError,
		normalizeHex,
		paletteSwatches,
		validateBrandKitForm,
		validateHex,
		validateLogoFile,
		type BrandKit,
		type BrandKitFormErrors,
		type BrandKitFormState,
		type BrandKitPaletteSet,
	} from './brandKits';

	type Props = {
		orgId: string;
		canManage: boolean;
		initialKits: BrandKit[];
		initialError?: string;
		theme?: 'light' | 'dark' | 'system';
	};

	let { orgId, canManage, initialKits, initialError = '', theme = 'system' }: Props = $props();

	const baseUrl = $derived(`/settings/workspaces/${encodeURIComponent(orgId)}/brand-kits`);

	let kits = $state<BrandKit[]>([]);
	let loading = $state(false);
	let loadError = $state('');
	let notice = $state('');
	let initialized = false;

	$effect(() => {
		if (!initialized) {
			kits = initialKits;
			loadError = initialError;
			initialized = true;
		}
	});

	let editorOpen = $state(false);
	let editing = $state<BrandKit | null>(null);
	let form = $state<BrandKitFormState>(formStateFromBrandKit(null));
	let errors = $state<BrandKitFormErrors>({});
	let extractOnCreate = $state(false);
	let formError = $state('');
	let saving = $state(false);

	let pendingLogoFile = $state<File | null>(null);
	let pendingLogoPreview = $state<string | null>(null);
	let logoError = $state('');
	let uploadingLogo = $state(false);

	let defaultBusyId = $state<string | null>(null);
	let deleting = $state<BrandKit | null>(null);
	let deletingBusy = $state(false);

	const activeLogoSrc = $derived(
		pendingLogoPreview ?? (editing ? brandKitLogoHref(orgId, editing.logo_url) : null),
	);

	function clearPendingLogo() {
		if (pendingLogoPreview) {
			URL.revokeObjectURL(pendingLogoPreview);
		}
		pendingLogoPreview = null;
		pendingLogoFile = null;
		logoError = '';
	}

	function openCreate() {
		editing = null;
		form = formStateFromBrandKit(null);
		if (kits.length === 0) form.isDefault = true;
		errors = {};
		formError = '';
		extractOnCreate = false;
		clearPendingLogo();
		editorOpen = true;
	}

	function openEdit(kit: BrandKit) {
		editing = kit;
		form = formStateFromBrandKit(kit);
		errors = {};
		formError = '';
		extractOnCreate = false;
		clearPendingLogo();
		editorOpen = true;
	}

	function closeEditor() {
		if (saving || uploadingLogo) return;
		editorOpen = false;
		clearPendingLogo();
	}

	function setPaletteToken(key: keyof BrandKitPaletteSet, value: string) {
		form.palette = { ...form.palette, [key]: value };
		if (errors.palette) {
			errors = { ...errors, palette: undefined };
		}
	}

	function pickerHex(raw: string): string {
		return validateHex(raw) ?? '#000000';
	}

	async function reloadKits() {
		loading = true;
		loadError = '';
		try {
			const res = await fetch(baseUrl);
			if (!res.ok) {
				const body = (await res.json().catch(() => null)) as { message?: string } | null;
				loadError = body?.message || humanBrandKitError(res.status);
				return;
			}
			const data = (await res.json().catch(() => ({ brand_kits: [] }))) as { brand_kits?: BrandKit[] };
			kits = Array.isArray(data.brand_kits) ? data.brand_kits : [];
		} catch {
			loadError = humanBrandKitError(503);
		} finally {
			loading = false;
		}
	}

	async function uploadLogoToKit(kitId: string, file: File): Promise<BrandKit | null> {
		const validation = validateLogoFile(file);
		if (validation) {
			logoError = validation;
			return null;
		}
		uploadingLogo = true;
		logoError = '';
		try {
			const res = await fetch(`${baseUrl}/${encodeURIComponent(kitId)}/logo`, {
				method: 'POST',
				headers: { 'Content-Type': file.type },
				body: await file.arrayBuffer(),
			});
			if (!res.ok) {
				const body = (await res.json().catch(() => null)) as { message?: string } | null;
				logoError = body?.message || humanBrandKitError(res.status);
				return null;
			}
			const data = (await res.json()) as { kit?: BrandKit };
			return data.kit ?? null;
		} catch {
			logoError = humanBrandKitError(503);
			return null;
		} finally {
			uploadingLogo = false;
		}
	}

	async function handleLogoPick(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		const file = input.files?.[0] ?? null;
		input.value = '';
		if (!file) return;
		const validation = validateLogoFile(file);
		if (validation) {
			logoError = validation;
			return;
		}
		clearPendingLogo();
		if (editing) {
			const updated = await uploadLogoToKit(editing.id, file);
			if (updated) {
				editing = updated;
				upsertKit(updated);
				notice = `Updated logo for ${updated.name}.`;
			}
			return;
		}
		pendingLogoFile = file;
		pendingLogoPreview = URL.createObjectURL(file);
	}

	function upsertKit(next: BrandKit) {
		const exists = kits.some((item) => item.id === next.id);
		const updatedList = exists ? kits.map((item) => (item.id === next.id ? next : item)) : [...kits, next];
		kits = next.is_default
			? updatedList.map((item) => (item.id === next.id ? item : { ...item, is_default: false }))
			: updatedList;
		kits = [...kits].sort((a, b) => Number(b.is_default) - Number(a.is_default) || a.name.localeCompare(b.name));
	}

	async function saveKit(event?: SubmitEvent) {
		event?.preventDefault();
		if (saving) return;
		const shouldExtract = !editing && extractOnCreate;
		const nextErrors = validateBrandKitForm(form, shouldExtract);
		errors = nextErrors;
		if (Object.keys(nextErrors).length > 0) {
			formError = 'Check the highlighted fields and try again.';
			return;
		}
		saving = true;
		formError = '';
		const payload = buildBrandKitPayload(form, shouldExtract);
		try {
			const url = editing ? `${baseUrl}/${encodeURIComponent(editing.id)}` : baseUrl;
			const res = await fetch(url, {
				method: editing ? 'PUT' : 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify(payload),
			});
			if (!res.ok) {
				const body = (await res.json().catch(() => null)) as { message?: string } | null;
				formError = body?.message || humanBrandKitError(res.status);
				return;
			}
			let saved = (await res.json()) as BrandKit;
			if (!editing && pendingLogoFile) {
				const withLogo = await uploadLogoToKit(saved.id, pendingLogoFile);
				if (withLogo) saved = withLogo;
			}
			upsertKit(saved);
			notice = editing ? `Saved changes to ${saved.name}.` : `Created ${saved.name}.`;
			editorOpen = false;
			clearPendingLogo();
		} catch {
			formError = humanBrandKitError(503);
		} finally {
			saving = false;
		}
	}

	async function setDefault(kit: BrandKit) {
		if (kit.is_default || defaultBusyId) return;
		defaultBusyId = kit.id;
		loadError = '';
		try {
			const res = await fetch(`${baseUrl}/${encodeURIComponent(kit.id)}`, {
				method: 'PUT',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({ is_default: true }),
			});
			if (!res.ok) {
				const body = (await res.json().catch(() => null)) as { message?: string } | null;
				loadError = body?.message || humanBrandKitError(res.status);
				return;
			}
			const updated = (await res.json()) as BrandKit;
			upsertKit(updated);
			notice = `${updated.name} is now the workspace default.`;
		} catch {
			loadError = humanBrandKitError(503);
		} finally {
			defaultBusyId = null;
		}
	}

	async function confirmDelete() {
		if (!deleting || deletingBusy) return;
		const target = deleting;
		deletingBusy = true;
		loadError = '';
		try {
			const res = await fetch(`${baseUrl}/${encodeURIComponent(target.id)}`, { method: 'DELETE' });
			if (!res.ok) {
				const body = (await res.json().catch(() => null)) as { message?: string } | null;
				loadError = body?.message || humanBrandKitError(res.status);
				return;
			}
			kits = kits.filter((item) => item.id !== target.id);
			deleting = null;
			notice = `Deleted ${target.name}.`;
		} catch {
			loadError = humanBrandKitError(503);
		} finally {
			deletingBusy = false;
		}
	}

	function fontSummary(kit: BrandKit): string {
		const parts = [kit.typography?.heading, kit.typography?.body, kit.typography?.mono].filter(
			(value): value is string => Boolean(value && value.trim()),
		);
		return parts.length > 0 ? [...new Set(parts)].join(' / ') : 'Default fonts';
	}
</script>

<div class="bk-root" data-nv-root data-theme={theme}>
	<section class="bk-section" aria-labelledby="brand-kits-heading">
		<header class="bk-header">
			<div class="bk-heading-copy">
				<h2 id="brand-kits-heading" class="bk-title">Brand kits</h2>
				<p class="bk-subtitle">
					Save reusable colors, fonts, logos, and tone rules for your crew and instant palette swaps in Design Studio.
				</p>
			</div>
			{#if canManage && kits.length > 0 && !loading}
				<div class="bk-header-action">
					<Button variant="secondary" size="md" onclick={openCreate}>
						<Icon icon={Plus} size={14} />
						<span>Create brand kit</span>
					</Button>
				</div>
			{/if}
		</header>

		{#if notice}
			<div class="bk-notice" role="status" aria-live="polite">
				<span>{notice}</span>
				<button type="button" class="bk-notice-dismiss" aria-label="Dismiss message" onclick={() => (notice = '')}>
					Dismiss
				</button>
			</div>
		{/if}

		{#if loadError && kits.length > 0}
			<StateBanner kind="error" title="Could not update brand kits" detail={loadError} actionLabel="Try again" onAction={reloadKits} />
		{/if}

		{#if loading}
			<div class="bk-loading" role="status" aria-label="Loading brand kits">
				{#each [1, 2] as item (item)}
					<Card padding="md">
						<div class="bk-skel-card">
							<Skeleton shape="circle" width="40px" height="40px" />
							<div class="bk-skel-lines">
								<Skeleton shape="line" width="40%" height="15px" />
								<Skeleton shape="line" width="75%" height="12px" />
								<Skeleton shape="line" width="55%" height="12px" />
							</div>
						</div>
					</Card>
				{/each}
			</div>
		{:else if loadError && kits.length === 0}
			<StateBanner kind="error" title="Could not load brand kits" detail={loadError} actionLabel="Try again" onAction={reloadKits} />
		{:else if kits.length === 0}
			<StateBanner
				kind="empty"
				title="No brand kits yet"
				detail={canManage ? 'Create a brand kit so your crew keeps colors, fonts, and tone consistent across designs and builds.' : 'Ask a workspace owner or admin to add a brand kit for this team.'}
				actionLabel={canManage ? 'Create brand kit' : undefined}
				onAction={canManage ? openCreate : undefined}
			/>
		{:else}
			<ul class="bk-list">
				{#each kits as kit (kit.id)}
					{@const logoHref = brandKitLogoHref(orgId, kit.logo_url)}
					{@const swatches = paletteSwatches(kit.palette)}
					<li class="bk-item">
						<Card padding="none">
							<div class="bk-card-inner">
								<div class="bk-card-body">
									<div class="bk-card-top">
										<div class="bk-logo-frame" aria-hidden="true">
											{#if logoHref}
												<img src={logoHref} alt="" class="bk-logo-img" />
											{:else}
												<Icon icon={Palette} size={18} />
											{/if}
										</div>
										<div class="bk-card-badges">
											{#if kit.is_default}
												<Badge tone="accent" dot>Default</Badge>
											{/if}
											{#if kit.radii_px !== null && kit.radii_px !== undefined}
												<Badge tone="neutral">{kit.radii_px}px radius</Badge>
											{/if}
										</div>
									</div>

									<div class="bk-card-copy">
										<h3 class="bk-card-name">{kit.name}</h3>
										<p class="bk-card-meta">{fontSummary(kit)}</p>
									</div>

									{#if swatches.length > 0}
										<div class="bk-swatch-strip" aria-label="Color palette">
											{#each swatches as hex, idx (`${kit.id}-${idx}`)}
												<span class="bk-swatch-chip" title={hex}>
													<span class="bk-swatch-dot" style:background-color={hex}></span>
													<span class="bk-swatch-hex">{hex}</span>
												</span>
											{/each}
										</div>
									{/if}

									{#if kit.source_url}
										<a href={kit.source_url} target="_blank" rel="noopener noreferrer" class="bk-source-link">
											{kit.source_url}
										</a>
									{/if}

									{#if kit.tone_notes}
										<p class="bk-card-note">{kit.tone_notes}</p>
									{/if}
								</div>

								{#if canManage}
									<div class="bk-card-footer" data-count={kit.is_default ? '2' : '3'}>
										<Button variant="secondary" size="sm" onclick={() => openEdit(kit)}>
											<Icon icon={Pencil} size={13} />
											<span>Edit</span>
										</Button>
										<Button variant="danger" size="sm" onclick={() => (deleting = kit)}>
											<Icon icon={Trash2} size={13} />
											<span>Delete</span>
										</Button>
										{#if !kit.is_default}
											<Button
												variant="primary"
												size="sm"
												loading={defaultBusyId === kit.id}
												disabled={defaultBusyId !== null && defaultBusyId !== kit.id}
												onclick={() => void setDefault(kit)}
											>
												<Icon icon={Star} size={13} />
												<span>Set default</span>
											</Button>
										{/if}
									</div>
								{/if}
							</div>
						</Card>
					</li>
				{/each}
			</ul>
		{/if}
	</section>

	<Dialog
		open={editorOpen}
		title={editing ? `Edit ${editing.name}` : 'Create brand kit'}
		subtitle="Set your team’s colors, fonts, logo, and voice rules."
		size="lg"
		onclose={closeEditor}
	>
		<form id="bk-editor-form" class="bk-form" onsubmit={saveKit} novalidate>
			{#if formError}
				<StateBanner kind="error" title="Could not save brand kit" detail={formError} />
			{/if}

			<Input
				label="Kit name"
				value={form.name}
				placeholder="Warung Kopi Kita"
				maxlength={BRAND_KIT_LIMITS.maxNameChars}
				required
				error={errors.name}
				oninput={(v) => {
					form.name = v;
					if (errors.name) errors = { ...errors, name: undefined };
				}}
			/>

			<div class="bk-url-block">
				<Input
					label="Extract from website URL"
					inputmode="url"
					value={form.sourceUrl}
					placeholder="https://kopikita.id"
					maxlength={BRAND_KIT_LIMITS.maxSourceUrlChars}
					helper="Optional reference link used to keep source context or pull colors and fonts on create."
					error={errors.sourceUrl}
					oninput={(v) => {
						form.sourceUrl = v;
						if (errors.sourceUrl) errors = { ...errors, sourceUrl: undefined };
					}}
				/>
				{#if !editing}
					<div class="bk-switch-row">
						<div class="bk-switch-copy">
							<span class="bk-field-title">Pull colors and fonts from link</span>
							<span class="bk-field-hint">Uses the website link above instead of manual color values.</span>
						</div>
						<Switch bind:checked={extractOnCreate} label="Pull colors and fonts from link" />
					</div>
				{/if}
			</div>

			{#if !extractOnCreate}
				<div class="bk-group">
					<span class="bk-field-title">Color palette</span>
					<div class="bk-palette-grid">
						{#each PALETTE_FIELDS as token (token.key)}
							<div class="bk-color-cell">
								<div class="bk-color-label-row">
									<input
										type="color"
										class="bk-color-picker"
										aria-label={`${token.label} color picker`}
										value={pickerHex(form.palette[token.key])}
										oninput={(e) => setPaletteToken(token.key, normalizeHex(e.currentTarget.value))}
									/>
									<span class="bk-color-name">{token.label}</span>
								</div>
								<Input
									value={form.palette[token.key]}
									placeholder="#2563EB"
									size="sm"
									maxlength={7}
									oninput={(v) => setPaletteToken(token.key, v)}
								/>
							</div>
						{/each}
					</div>
					{#if errors.palette}
						<span class="bk-inline-error">{errors.palette}</span>
					{/if}
				</div>
			{/if}

			<div class="bk-group">
				<span class="bk-field-title">Typography</span>
				<div class="bk-font-grid">
					<Input
						label="Heading font"
						value={form.headingFont}
						placeholder="Plus Jakarta Sans"
						maxlength={BRAND_KIT_LIMITS.maxFontChars}
						oninput={(v) => (form.headingFont = v)}
					/>
					<Input
						label="Body font"
						value={form.bodyFont}
						placeholder="Inter"
						maxlength={BRAND_KIT_LIMITS.maxFontChars}
						oninput={(v) => (form.bodyFont = v)}
					/>
					<Input
						label="Mono font"
						value={form.monoFont}
						placeholder="JetBrains Mono"
						maxlength={BRAND_KIT_LIMITS.maxFontChars}
						oninput={(v) => (form.monoFont = v)}
					/>
				</div>
				{#if errors.typography}
					<span class="bk-inline-error">{errors.typography}</span>
				{/if}
			</div>

			<div class="bk-meta-grid">
				<Input
					label="Corner radius (px)"
					inputmode="numeric"
					value={form.radiiInput}
					placeholder="12"
					helper="Whole number from 0 to 48."
					error={errors.radiiInput}
					oninput={(v) => {
						form.radiiInput = v;
						if (errors.radiiInput) errors = { ...errors, radiiInput: undefined };
					}}
				/>

				<div class="bk-logo-field">
					<span class="bk-field-title">Logo image</span>
					<div class="bk-logo-control">
						<div class="bk-logo-preview" aria-hidden="true">
							{#if activeLogoSrc}
								<img src={activeLogoSrc} alt="" class="bk-logo-img" />
							{:else}
								<Icon icon={ImagePlus} size={18} />
							{/if}
						</div>
						<label class="bk-upload-btn" data-disabled={uploadingLogo ? 'true' : undefined}>
							<Icon icon={Upload} size={14} />
							<span>{uploadingLogo ? 'Uploading...' : activeLogoSrc ? 'Replace logo' : 'Upload logo'}</span>
							<input
								type="file"
								class="bk-file-input"
								accept="image/png,image/jpeg,image/webp,image/gif"
								disabled={uploadingLogo || saving}
								onchange={handleLogoPick}
							/>
						</label>
					</div>
					<span class="bk-field-hint">PNG, JPEG, WebP, or GIF, up to 2 MB.</span>
					{#if logoError}
						<span class="bk-inline-error">{logoError}</span>
					{/if}
				</div>
			</div>

			<Textarea
				label="Tone notes"
				value={form.toneNotes}
				rows={3}
				maxlength={BRAND_KIT_LIMITS.maxToneChars}
				placeholder="Warm, direct, and easy to skim for local café owners."
				error={errors.toneNotes}
				oninput={(v) => (form.toneNotes = v)}
			/>

			<Textarea
				label="Do’s and don’ts"
				value={form.dosAndDonts}
				rows={3}
				maxlength={BRAND_KIT_LIMITS.maxDosAndDontsChars}
				placeholder="Do keep buttons clear. Don’t use neon gradients or tiny labels."
				error={errors.dosAndDonts}
				oninput={(v) => (form.dosAndDonts = v)}
			/>

			<div class="bk-switch-row">
				<div class="bk-switch-copy">
					<span class="bk-field-title">Set as workspace default</span>
					<span class="bk-field-hint">Used automatically when no project design overrides it.</span>
				</div>
				<Switch bind:checked={form.isDefault} label="Set as workspace default" />
			</div>
		</form>

		{#snippet footer()}
			<Button variant="secondary" disabled={saving || uploadingLogo} onclick={closeEditor}>
				<span>Cancel</span>
			</Button>
			<Button type="submit" form="bk-editor-form" variant="primary" loading={saving} disabled={uploadingLogo}>
				<span>{editing ? 'Save changes' : extractOnCreate ? 'Create & extract' : 'Create brand kit'}</span>
			</Button>
		{/snippet}
	</Dialog>

	<Dialog
		open={deleting !== null}
		title={deleting ? `Delete ${deleting.name}?` : 'Delete brand kit'}
		subtitle="This removes the brand kit from this workspace."
		size="sm"
		onclose={() => {
			if (!deletingBusy) deleting = null;
		}}
	>
		<p class="bk-confirm-copy">
			Existing designs keep the colors already applied to them, but this kit will no longer appear in the palette picker.
		</p>
		{#snippet footer()}
			<Button variant="secondary" disabled={deletingBusy} onclick={() => (deleting = null)}>
				<span>Cancel</span>
			</Button>
			<Button variant="danger" loading={deletingBusy} onclick={() => void confirmDelete()}>
				<span>Delete brand kit</span>
			</Button>
		{/snippet}
	</Dialog>
</div>

<style>
	.bk-root {
		container-type: inline-size;
		width: 100%;
		color: var(--nv-text);
		-webkit-tap-highlight-color: transparent;
	}

	.bk-section {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.bk-header {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-start;
		justify-content: space-between;
		gap: 12px;
	}

	.bk-heading-copy {
		display: flex;
		min-width: 0;
		flex: 1 1 220px;
		flex-direction: column;
		gap: 4px;
	}

	.bk-title {
		margin: 0;
		font-size: var(--nv-text-title);
		font-weight: 600;
		line-height: 1.3;
		letter-spacing: -0.01em;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.bk-subtitle {
		margin: 0;
		font-size: var(--nv-text-meta);
		line-height: 1.45;
		color: var(--nv-text-2);
	}

	.bk-notice {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 10px 14px;
		border-radius: var(--nv-r-md);
		border: 1px solid color-mix(in oklab, var(--nv-accent) 30%, transparent);
		background: var(--nv-accent-soft);
		color: var(--nv-text);
		font-size: var(--nv-text-meta);
	}

	.bk-notice-dismiss {
		border: 0;
		background: transparent;
		color: var(--nv-accent-text);
		font: inherit;
		font-weight: 600;
		cursor: pointer;
		touch-action: manipulation;
		min-height: 32px;
		padding-inline: 6px;
		border-radius: var(--nv-r-sm);
		transition: opacity var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.bk-notice-dismiss:active {
		transform: scale(0.97);
	}

	.bk-loading {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.bk-skel-card {
		display: flex;
		align-items: flex-start;
		gap: 12px;
	}

	.bk-skel-lines {
		display: flex;
		flex: 1;
		min-width: 0;
		flex-direction: column;
		gap: 8px;
	}

	.bk-list {
		margin: 0;
		padding: 0;
		list-style: none;
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.bk-item {
		margin: 0;
	}

	.bk-card-inner {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
	}

	.bk-card-body {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 16px;
	}

	.bk-card-top {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
	}

	.bk-logo-frame {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 40px;
		height: 40px;
		flex-shrink: 0;
		overflow: hidden;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		color: var(--nv-text-3);
	}

	.bk-logo-img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		outline: 1px solid var(--nv-img-outline);
		outline-offset: -1px;
	}

	.bk-card-badges {
		display: flex;
		flex-wrap: wrap;
		justify-content: flex-end;
		gap: 6px;
	}

	.bk-card-copy {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 2px;
	}

	.bk-card-name {
		margin: 0;
		font-size: var(--nv-text-title);
		font-weight: 600;
		line-height: 1.3;
		letter-spacing: -0.01em;
		color: var(--nv-text);
		overflow-wrap: anywhere;
	}

	.bk-card-meta {
		margin: 0;
		font-size: var(--nv-text-meta);
		line-height: 1.4;
		color: var(--nv-text-2);
		overflow-wrap: anywhere;
	}

	.bk-swatch-strip {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}

	.bk-swatch-chip {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		min-height: 26px;
		padding: 2px 8px 2px 4px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.bk-swatch-dot {
		width: 16px;
		height: 16px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border-strong);
		flex-shrink: 0;
	}

	.bk-swatch-hex {
		font-family: var(--nv-font-mono);
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-2);
	}

	.bk-source-link {
		font-size: var(--nv-text-meta);
		color: var(--nv-accent-text);
		text-decoration: none;
		overflow-wrap: anywhere;
		width: fit-content;
	}

	@media (hover: hover) and (pointer: fine) {
		.bk-source-link:hover {
			text-decoration: underline;
		}
	}

	.bk-card-note {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.45;
		color: var(--nv-text-2);
		overflow-wrap: anywhere;
	}

	.bk-card-footer {
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
		padding: 10px 16px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.bk-form {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.bk-url-block,
	.bk-group {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.bk-field-title {
		font-size: var(--nv-text-meta);
		font-weight: 600;
		color: var(--nv-text);
	}

	.bk-field-hint {
		font-size: var(--nv-text-meta);
		line-height: 1.4;
		color: var(--nv-text-3);
	}

	.bk-inline-error {
		font-size: var(--nv-text-meta);
		color: var(--nv-danger);
	}

	.bk-palette-grid {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 10px;
	}

	.bk-color-cell {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 6px;
		padding: 10px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.bk-color-label-row {
		display: flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}

	.bk-color-picker {
		width: 28px;
		height: 28px;
		padding: 0;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-xs);
		background: transparent;
		cursor: pointer;
		flex-shrink: 0;
	}

	.bk-color-name {
		font-size: var(--nv-text-meta);
		font-weight: 500;
		color: var(--nv-text-2);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.bk-font-grid {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 10px;
	}

	.bk-meta-grid {
		display: grid;
		grid-template-columns: minmax(0, 1fr) minmax(0, 1.4fr);
		gap: 12px;
		align-items: start;
	}

	.bk-logo-field {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.bk-logo-control {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 10px;
	}

	.bk-logo-preview {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 44px;
		height: 44px;
		overflow: hidden;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		color: var(--nv-text-3);
		flex-shrink: 0;
	}

	.bk-upload-btn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		min-height: 40px;
		padding-inline: 12px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: var(--nv-text-control);
		font-weight: 600;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.bk-upload-btn:active {
		transform: scale(0.97);
	}

	.bk-upload-btn[data-disabled='true'] {
		opacity: 0.5;
		cursor: not-allowed;
	}

	@media (hover: hover) and (pointer: fine) {
		.bk-upload-btn:hover:not([data-disabled='true']) {
			background: var(--nv-surface-hover);
		}
	}

	.bk-file-input {
		position: absolute;
		width: 1px;
		height: 1px;
		opacity: 0;
		pointer-events: none;
	}

	.bk-switch-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.bk-switch-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.bk-confirm-copy {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	@container (max-width: 440px) {
		.bk-header-action {
			width: 100%;
		}

		.bk-header-action :global(.nv-btn) {
			width: 100%;
			min-height: 44px;
			font-size: var(--nv-text-control);
			border-radius: var(--nv-r-md);
		}

		.bk-card-footer {
			display: grid;
			grid-template-columns: repeat(2, minmax(0, 1fr));
			gap: 8px;
			padding: 12px;
		}

		.bk-card-footer[data-count='3'] :global(.nv-btn:last-child) {
			grid-column: 1 / -1;
		}

		.bk-card-footer :global(.nv-btn) {
			width: 100%;
			min-height: 44px;
			font-size: var(--nv-text-control);
			border-radius: var(--nv-r-md);
		}

		.bk-palette-grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.bk-font-grid,
		.bk-meta-grid {
			grid-template-columns: minmax(0, 1fr);
		}

		.bk-upload-btn {
			min-height: 44px;
			width: 100%;
			justify-content: center;
			border-radius: var(--nv-r-md);
		}

		.bk-notice-dismiss {
			min-height: 44px;
		}

		.bk-section :global(.sb-empty .nv-btn),
		.bk-section :global(.sb-banner .nv-btn) {
			width: 100%;
			min-height: 44px;
			font-size: var(--nv-text-control);
			border-radius: var(--nv-r-md);
		}
	}
</style>
