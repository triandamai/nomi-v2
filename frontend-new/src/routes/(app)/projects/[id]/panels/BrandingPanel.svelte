<script lang="ts">
	import { ArrowUpRight, Image, Plus, Trash2, Upload } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type { BrandingThemeMode, ProjectSeoInput } from '$lib/adapters/api';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import Switch from '$lib/ui/primitives/Switch.svelte';
	import Textarea from '$lib/ui/primitives/Textarea.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';

	export type BrandingTab = 'browser' | 'social' | 'theme' | 'badge';

	export type BrandingPanelProps = {
		tabTitle?: string;
		faviconUrl?: string;
		linkTitle?: string;
		linkDescription?: string;
		linkImageUrl?: string;
		themeMode?: BrandingThemeMode;
		accentColor?: string;
		showBadge?: boolean;
		canHideBadge?: boolean;
		planName?: string;
		fallbackTitle?: string;
		fallbackDescription?: string;
		previewHost?: string;
		canEdit?: boolean;
		loading?: boolean;
		failed?: boolean;
		saving?: boolean;
		iconUploading?: boolean;
		bannerUploading?: boolean;
		onRetry?: () => void;
		onUploadIcon?: (file: File) => void;
		onRemoveIcon?: () => void;
		onUploadBanner?: (file: File) => void;
		onRemoveBanner?: () => void;
		onSave?: (payload: ProjectSeoInput) => void;
		class?: string;
	};

	const ACCENT_PRESETS: { label: string; hex: string }[] = [
		{ label: 'Emerald', hex: '#10b981' },
		{ label: 'Blue', hex: '#2563eb' },
		{ label: 'Violet', hex: '#7c3aed' },
		{ label: 'Amber', hex: '#d97706' },
		{ label: 'Rose', hex: '#e11d48' },
		{ label: 'Ink', hex: '#18181b' },
	];

	const HEX_RE = /^#[0-9a-fA-F]{6}$/;

	let {
		tabTitle = $bindable(''),
		faviconUrl = $bindable(''),
		linkTitle = $bindable(''),
		linkDescription = $bindable(''),
		linkImageUrl = $bindable(''),
		themeMode = $bindable<BrandingThemeMode>('system'),
		accentColor = $bindable('#10b981'),
		showBadge = $bindable(true),
		canHideBadge = true,
		planName = 'Free',
		fallbackTitle = '',
		fallbackDescription = '',
		previewHost = 'your-app.nomi.app',
		canEdit = true,
		loading = false,
		failed = false,
		saving = false,
		iconUploading = false,
		bannerUploading = false,
		onRetry,
		onUploadIcon,
		onRemoveIcon,
		onUploadBanner,
		onRemoveBanner,
		onSave,
		class: className = '',
	}: BrandingPanelProps = $props();

	let activeTab = $state<BrandingTab>('browser');
	let iconInput = $state<HTMLInputElement>();
	let bannerInput = $state<HTMLInputElement>();
	let localIconUrl = $state<string | null>(null);
	let localBannerUrl = $state<string | null>(null);
	let tabEls = $state<HTMLButtonElement[]>([]);

	const tabs = $derived<{ id: BrandingTab; label: string }[]>([
		{ id: 'browser', label: m.branding_tab_browser() },
		{ id: 'social', label: m.branding_tab_social() },
		{ id: 'theme', label: m.branding_tab_theme() },
		{ id: 'badge', label: m.branding_tab_badge() },
	]);

	const effectiveTabTitle = $derived(tabTitle.trim() || fallbackTitle || m.branding_tab_title_placeholder());
	const effectiveLinkTitle = $derived(linkTitle.trim() || tabTitle.trim() || fallbackTitle || m.branding_link_title_placeholder());
	const effectiveLinkDescription = $derived(linkDescription.trim() || fallbackDescription || m.branding_link_description_placeholder());
	const effectiveIcon = $derived(localIconUrl || faviconUrl.trim());
	const effectiveBanner = $derived(localBannerUrl || linkImageUrl.trim());
	const safeAccent = $derived(HEX_RE.test(accentColor.trim()) ? accentColor.trim() : '#10b981');
	const badgeVisible = $derived(canHideBadge ? showBadge : true);

	$effect(() => {
		if (faviconUrl && localIconUrl) {
			URL.revokeObjectURL(localIconUrl);
			localIconUrl = null;
		}
	});

	$effect(() => {
		if (linkImageUrl && localBannerUrl) {
			URL.revokeObjectURL(localBannerUrl);
			localBannerUrl = null;
		}
	});

	function handleIconChange(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		input.value = '';
		if (!file) return;
		if (localIconUrl) URL.revokeObjectURL(localIconUrl);
		localIconUrl = URL.createObjectURL(file);
		onUploadIcon?.(file);
	}

	function handleRemoveIcon() {
		if (localIconUrl) {
			URL.revokeObjectURL(localIconUrl);
			localIconUrl = null;
		}
		faviconUrl = '';
		onRemoveIcon?.();
	}

	function handleBannerChange(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		input.value = '';
		if (!file) return;
		if (localBannerUrl) URL.revokeObjectURL(localBannerUrl);
		localBannerUrl = URL.createObjectURL(file);
		onUploadBanner?.(file);
	}

	function handleRemoveBanner() {
		if (localBannerUrl) {
			URL.revokeObjectURL(localBannerUrl);
			localBannerUrl = null;
		}
		linkImageUrl = '';
		onRemoveBanner?.();
	}

	function handleTabKeyDown(event: KeyboardEvent, index: number) {
		if (event.key !== 'ArrowRight' && event.key !== 'ArrowLeft') return;
		event.preventDefault();
		const step = event.key === 'ArrowRight' ? 1 : -1;
		const nextIndex = (index + step + tabs.length) % tabs.length;
		activeTab = tabs[nextIndex].id;
		tabEls[nextIndex]?.focus();
	}

	function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		onSave?.({
			title: tabTitle.trim(),
			og_title: linkTitle.trim(),
			og_description: linkDescription.trim(),
			og_image_url: linkImageUrl.trim(),
			favicon_url: faviconUrl.trim(),
			branding_theme: themeMode,
			branding_accent: safeAccent,
			show_nomi_badge: badgeVisible,
		});
	}
</script>

<section class={`br-root ${className}`.trim()} aria-label={m.workspace_branding()}>
	{#if loading}
		<div class="br-loading" role="status" aria-label={m.workspace_branding()}>
			<Skeleton shape="line" height="36px" />
			<div class="br-loading-grid">
				<Skeleton shape="card" height="180px" />
				<Skeleton shape="card" height="180px" />
			</div>
		</div>
	{:else if failed}
		<StateBanner
			kind="error"
			title={m.branding_load_failed()}
			detail={m.branding_load_failed_body()}
			actionLabel={m.home_retry()}
			onAction={onRetry}
		/>
	{:else}
		<form class="br-form" onsubmit={handleSubmit}>
			<div class="br-tabs" role="tablist" aria-label={m.workspace_branding()}>
				{#each tabs as tab, idx (tab.id)}
					<button
						bind:this={tabEls[idx]}
						type="button"
						role="tab"
						class="br-tab"
						aria-selected={activeTab === tab.id}
						tabindex={activeTab === tab.id ? 0 : -1}
						data-active={activeTab === tab.id ? 'true' : undefined}
						onclick={() => (activeTab = tab.id)}
						onkeydown={(event) => handleTabKeyDown(event, idx)}
					>
						{tab.label}
					</button>
				{/each}
			</div>

			{#if activeTab === 'browser'}
				<div class="br-grid" role="tabpanel" aria-label={m.branding_tab_browser()}>
					<div class="br-col">
						<div class="br-sec-head">
							<h3 class="br-sec-title">{m.branding_browser_heading()}</h3>
							<p class="br-sec-hint">{m.branding_browser_hint()}</p>
						</div>

						<Input
							label={m.branding_tab_title_label()}
							placeholder={fallbackTitle || m.branding_tab_title_placeholder()}
							bind:value={tabTitle}
							disabled={!canEdit}
						/>

						<div class="br-field">
							<span class="br-label">{m.branding_tab_icon_label()}</span>
							<input
								bind:this={iconInput}
								type="file"
								class="br-file-hidden"
								accept="image/png,image/jpeg,image/webp,image/gif,image/x-icon,.ico"
								disabled={!canEdit || iconUploading}
								onchange={handleIconChange}
							/>
							<div class="br-dropzone">
								<div class="br-icon-preview">
									{#if effectiveIcon}
										<img src={effectiveIcon} alt="" class="br-icon-img" />
									{:else}
										<Mascot agent="nomi" size={32} live={false} />
									{/if}
								</div>
								<p class="br-drop-hint">{m.branding_tab_icon_hint()}</p>
								{#if canEdit}
									<div class="br-drop-actions">
										<Button
											variant="secondary"
											size="sm"
											loading={iconUploading}
											onclick={() => iconInput?.click()}
										>
											<Icon icon={Upload} size={13} />
											<span>
												{iconUploading
													? m.branding_tab_icon_uploading()
													: effectiveIcon
														? m.branding_tab_icon_replace()
														: m.branding_tab_icon_upload()}
											</span>
										</Button>
										{#if effectiveIcon}
											<Button variant="ghost" size="sm" onclick={handleRemoveIcon}>
												<Icon icon={Trash2} size={13} />
												<span>{m.branding_tab_icon_remove()}</span>
											</Button>
										{/if}
									</div>
								{/if}
							</div>
						</div>
					</div>

					<div class="br-col">
						<span class="br-label">{m.branding_preview_label()}</span>
						<div class="br-stage" data-nv-dot-canvas="">
							<div class="br-browser-window" data-branding-browser-tab="">
								<div class="br-browser-bar">
									<div class="br-traffic" aria-hidden="true">
										<span class="br-dot" data-tone="close"></span>
										<span class="br-dot" data-tone="min"></span>
										<span class="br-dot" data-tone="max"></span>
									</div>
									<div class="br-browser-tab">
										{#if effectiveIcon}
											<img src={effectiveIcon} alt="" class="br-tab-fav" />
										{:else}
											<Mascot agent="nomi" size={16} live={false} />
										{/if}
										<span class="br-tab-text">{effectiveTabTitle}</span>
									</div>
									<span class="br-tab-plus" aria-hidden="true">
										<Icon icon={Plus} size={13} />
									</span>
								</div>
								<div class="br-browser-body"></div>
							</div>
						</div>
					</div>
				</div>
			{:else if activeTab === 'social'}
				<div class="br-grid" role="tabpanel" aria-label={m.branding_tab_social()}>
					<div class="br-col">
						<div class="br-sec-head">
							<h3 class="br-sec-title">{m.branding_social_heading()}</h3>
							<p class="br-sec-hint">{m.branding_social_hint()}</p>
						</div>

						<Input
							label={m.branding_link_title_label()}
							placeholder={fallbackTitle || m.branding_link_title_placeholder()}
							bind:value={linkTitle}
							disabled={!canEdit}
						/>

						<Textarea
							label={m.branding_link_description_label()}
							placeholder={fallbackDescription || m.branding_link_description_placeholder()}
							rows={3}
							bind:value={linkDescription}
							disabled={!canEdit}
						/>

						<div class="br-field">
							<span class="br-label">{m.branding_link_image_label()}</span>
							<input
								bind:this={bannerInput}
								type="file"
								class="br-file-hidden"
								accept="image/png,image/jpeg,image/webp,image/gif"
								disabled={!canEdit || bannerUploading}
								onchange={handleBannerChange}
							/>
							<div class="br-dropzone">
								{#if effectiveBanner}
									<div class="br-banner-thumb">
										<img src={effectiveBanner} alt="" />
									</div>
								{:else}
									<span class="br-drop-ic" aria-hidden="true">
										<Icon icon={Image} size={20} />
									</span>
									<span class="br-drop-title">{m.branding_link_image_drop()}</span>
								{/if}
								<p class="br-drop-hint">{m.branding_link_image_hint()}</p>
								{#if canEdit}
									<div class="br-drop-actions">
										<Button
											variant="secondary"
											size="sm"
											loading={bannerUploading}
											onclick={() => bannerInput?.click()}
										>
											<Icon icon={Upload} size={13} />
											<span>
												{bannerUploading ? m.seo_banner_uploading() : m.seo_banner_upload()}
											</span>
										</Button>
										{#if effectiveBanner}
											<Button variant="ghost" size="sm" onclick={handleRemoveBanner}>
												<Icon icon={Trash2} size={13} />
												<span>{m.seo_banner_remove()}</span>
											</Button>
										{/if}
									</div>
								{/if}
							</div>
						</div>
					</div>

					<div class="br-col">
						<span class="br-label">{m.branding_preview_label()}</span>
						<div class="br-social-wrap">
							<article class="br-social-card" data-branding-social-card="">
								<div class="br-social-media" data-nv-dot-canvas="">
									{#if effectiveBanner}
										<img src={effectiveBanner} alt="" class="br-social-img" />
									{:else}
										<span class="br-social-hero">{effectiveLinkTitle}</span>
										<div class="br-social-stamp">
											<span class="br-social-stamp-top">
												<Mascot agent="nomi" size={16} live={false} />
												<span>{m.branding_built_with()}</span>
											</span>
											<span class="br-social-stamp-host">{previewHost}</span>
										</div>
									{/if}
								</div>
								<div class="br-social-meta">
									<strong class="br-social-title">{effectiveLinkTitle}</strong>
									<p class="br-social-desc">{effectiveLinkDescription}</p>
									<span class="br-social-host">{previewHost}</span>
								</div>
							</article>
							<div class="br-chat-bubble">{m.branding_social_bubble()}</div>
						</div>
					</div>
				</div>
			{:else if activeTab === 'theme'}
				<div class="br-grid" role="tabpanel" aria-label={m.branding_tab_theme()}>
					<div class="br-col">
						<div class="br-sec-head">
							<h3 class="br-sec-title">{m.branding_theme_heading()}</h3>
							<p class="br-sec-hint">{m.branding_theme_hint()}</p>
						</div>

						<div class="br-field">
							<span class="br-label">{m.branding_theme_mode_label()}</span>
							<Segmented
								ariaLabel={m.branding_theme_mode_label()}
								size="sm"
								options={[
									{ value: 'system', label: m.branding_theme_system() },
									{ value: 'light', label: m.branding_theme_light() },
									{ value: 'dark', label: m.branding_theme_dark() },
								]}
								value={themeMode}
								onchange={(next) => {
									if (!canEdit) return;
									themeMode = next === 'light' || next === 'dark' ? next : 'system';
								}}
							/>
						</div>

						<div class="br-field">
							<span class="br-label">{m.branding_accent_label()}</span>
							<div class="br-swatches" role="radiogroup" aria-label={m.branding_accent_label()}>
								{#each ACCENT_PRESETS as swatch (swatch.hex)}
									<button
										type="button"
										role="radio"
										class="br-swatch"
										aria-label={swatch.label}
										aria-checked={safeAccent.toLowerCase() === swatch.hex}
										data-active={safeAccent.toLowerCase() === swatch.hex ? 'true' : undefined}
										disabled={!canEdit}
										onclick={() => (accentColor = swatch.hex)}
									>
										<span class="br-swatch-dot" style:background-color={swatch.hex}></span>
									</button>
								{/each}
							</div>
							<Input
								label={m.branding_accent_custom()}
								placeholder="#10b981"
								bind:value={accentColor}
								disabled={!canEdit}
							/>
							<p class="br-drop-hint">{m.branding_accent_hint()}</p>
						</div>
					</div>

					<div class="br-col">
						<span class="br-label">{m.branding_preview_label()}</span>
						<div class="br-stage" data-nv-dot-canvas="">
							<div
								class="br-theme-window"
								data-branding-theme-preview=""
								data-preview-mode={themeMode}
								data-theme={themeMode === 'light' || themeMode === 'dark' ? themeMode : undefined}
								style:--br-accent={safeAccent}
							>
								<div class="br-theme-top">
									<div class="br-theme-brand">
										<span class="br-theme-dot"></span>
										<span class="br-theme-title">{effectiveTabTitle}</span>
									</div>
									<span class="br-theme-cta">Open</span>
								</div>
								<div class="br-theme-body">
									<div class="br-theme-card">
										<span class="br-theme-line br-theme-line-lg"></span>
										<span class="br-theme-line br-theme-line-sm"></span>
									</div>
									<div class="br-theme-row">
										<span class="br-theme-pill"></span>
										<span class="br-theme-line br-theme-line-md"></span>
									</div>
								</div>
							</div>
						</div>
					</div>
				</div>
			{:else}
				<div class="br-grid" role="tabpanel" aria-label={m.branding_tab_badge()}>
					<div class="br-col">
						<div class="br-sec-head">
							<div class="br-badge-head-row">
								<h3 class="br-sec-title">{m.branding_badge_heading()}</h3>
								{#if !canHideBadge}
									<Badge tone="accent">{m.branding_badge_plan_tag()}</Badge>
								{/if}
							</div>
							<p class="br-sec-hint">
								{canHideBadge ? m.branding_badge_hint() : m.branding_badge_upgrade_hint()}
							</p>
						</div>

						<div class="br-field">
							<span class="br-label">{m.branding_badge_toggle_label()}</span>
							<div class="br-toggle-card">
								<span class="br-toggle-copy">{m.branding_badge_visibility()}</span>
								<Switch
									label={m.branding_badge_toggle_label()}
									checked={badgeVisible}
									disabled={!canEdit || !canHideBadge}
									onchange={(next) => (showBadge = next)}
								/>
							</div>
						</div>

						{#if !canHideBadge}
							<div class="br-upgrade-row">
								<span class="br-upgrade-meta">{planName}</span>
								<Button variant="secondary" size="sm" href="/settings?tab=billing">
									<span>{m.branding_badge_upgrade_cta()}</span>
									<Icon icon={ArrowUpRight} size={13} />
								</Button>
							</div>
						{/if}
					</div>

					<div class="br-col">
						<span class="br-label">{m.branding_preview_label()}</span>
						<div class="br-stage" data-nv-dot-canvas="">
							<div class="br-browser-window br-browser-window-tall">
								<div class="br-browser-bar">
									<div class="br-traffic" aria-hidden="true">
										<span class="br-dot" data-tone="close"></span>
										<span class="br-dot" data-tone="min"></span>
										<span class="br-dot" data-tone="max"></span>
									</div>
									<div class="br-browser-tab">
										{#if effectiveIcon}
											<img src={effectiveIcon} alt="" class="br-tab-fav" />
										{:else}
											<Mascot agent="nomi" size={16} live={false} />
										{/if}
										<span class="br-tab-text">{effectiveTabTitle}</span>
									</div>
									<span class="br-tab-plus" aria-hidden="true">
										<Icon icon={Plus} size={13} />
									</span>
								</div>
								<div class="br-badge-canvas">
									<span class="br-badge-placeholder">{m.branding_preview_canvas_placeholder()}</span>
									{#if badgeVisible}
										<span class="br-nomi-pill" data-branding-badge-pill="">
											<Mascot agent="nomi" size={16} live={false} />
											<span>{m.branding_built_with()}</span>
										</span>
									{/if}
								</div>
							</div>
						</div>
					</div>
				</div>
			{/if}

			{#if canEdit}
				<div class="br-foot">
					<Button type="submit" variant="primary" size="md" loading={saving}>
						<span>{saving ? m.branding_saving() : m.branding_save()}</span>
					</Button>
				</div>
			{/if}
		</form>
	{/if}
</section>

<style>
	.br-root {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		gap: 20px;
		min-width: 0;
	}

	.br-loading {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.br-loading-grid {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 20px;
	}

	.br-form {
		display: flex;
		flex-direction: column;
		gap: 24px;
		min-width: 0;
	}

	.br-tabs {
		display: flex;
		align-items: center;
		gap: 20px;
		border-bottom: 1px solid var(--nv-border);
		overflow-x: auto;
		scrollbar-width: none;
	}

	.br-tabs::-webkit-scrollbar {
		display: none;
	}

	.br-tab {
		position: relative;
		flex: 0 0 auto;
		padding: 8px 0 12px;
		border: none;
		background: transparent;
		color: var(--nv-text-2);
		font: 500 13px/1.3 var(--nv-font-sans);
		white-space: nowrap;
		cursor: pointer;
		transition: color var(--nv-dur-fast) var(--nv-ease-out);
	}

	.br-tab:hover {
		color: var(--nv-text);
	}

	.br-tab[data-active='true'] {
		color: var(--nv-text);
		font-weight: 600;
	}

	.br-tab[data-active='true']::after {
		content: '';
		position: absolute;
		left: 0;
		right: 0;
		bottom: -1px;
		height: 2px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-text);
	}

	.br-grid {
		display: grid;
		grid-template-columns: minmax(0, 1.05fr) minmax(0, 0.95fr);
		gap: 24px;
		align-items: start;
		min-width: 0;
	}

	.br-col {
		display: flex;
		flex-direction: column;
		gap: 16px;
		min-width: 0;
	}

	.br-sec-head {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.br-badge-head-row {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-wrap: wrap;
	}

	.br-sec-title {
		margin: 0;
		font: 600 15px/1.3 var(--nv-font-sans);
		color: var(--nv-text);
		letter-spacing: -0.01em;
	}

	.br-sec-hint {
		margin: 0;
		font: 400 13px/1.5 var(--nv-font-sans);
		color: var(--nv-text-2);
	}

	.br-field {
		display: flex;
		flex-direction: column;
		gap: 8px;
		min-width: 0;
	}

	.br-label {
		font: 500 13px/1.3 var(--nv-font-sans);
		color: var(--nv-text);
	}

	.br-file-hidden {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip: rect(0 0 0 0);
		white-space: nowrap;
	}

	.br-dropzone {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 12px;
		padding: 20px 16px;
		border: 1px dashed var(--nv-border-strong);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		text-align: center;
	}

	.br-icon-preview {
		width: 48px;
		height: 48px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		display: grid;
		place-items: center;
		overflow: hidden;
	}

	.br-icon-img {
		width: 32px;
		height: 32px;
		object-fit: contain;
	}

	.br-banner-thumb {
		width: 100%;
		max-width: 240px;
		aspect-ratio: 1200 / 630;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		overflow: hidden;
		background: var(--nv-surface-2);
	}

	.br-banner-thumb img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}

	.br-drop-ic {
		color: var(--nv-text-3);
		display: inline-flex;
	}

	.br-drop-title {
		font: 500 13px/1.3 var(--nv-font-sans);
		color: var(--nv-text);
	}

	.br-drop-hint {
		margin: 0;
		font: 400 12px/1.4 var(--nv-font-sans);
		color: var(--nv-text-3);
	}

	.br-drop-actions {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 8px;
		flex-wrap: wrap;
	}

	.br-stage {
		padding: 24px 16px 0;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: color-mix(in oklab, var(--nv-accent) 12%, var(--nv-surface-2));
		overflow: hidden;
	}

	.br-browser-window {
		display: flex;
		flex-direction: column;
		border-radius: var(--nv-r-lg) var(--nv-r-lg) 0 0;
		border: 1px solid var(--nv-border-strong);
		border-bottom: none;
		background: var(--nv-surface);
		overflow: hidden;
		box-shadow: var(--nv-shadow-sm);
	}

	.br-browser-window-tall {
		margin-bottom: 16px;
		border-bottom: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-lg);
	}

	.br-browser-bar {
		display: flex;
		align-items: flex-end;
		gap: 8px;
		padding: 8px 12px 0;
		background: var(--nv-surface-2);
		border-bottom: 1px solid var(--nv-border);
	}

	.br-traffic {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		padding-bottom: 8px;
		flex-shrink: 0;
	}

	.br-dot {
		width: 8px;
		height: 8px;
		border-radius: var(--nv-r-pill);
	}

	.br-dot[data-tone='close'] {
		background: var(--nv-danger);
	}

	.br-dot[data-tone='min'] {
		background: var(--nv-warn);
	}

	.br-dot[data-tone='max'] {
		background: var(--nv-accent);
	}

	.br-browser-tab {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
		max-width: 200px;
		padding: 8px 12px;
		border-radius: var(--nv-r-md) var(--nv-r-md) 0 0;
		border: 1px solid var(--nv-border);
		border-bottom: none;
		background: var(--nv-surface);
		margin-bottom: -1px;
	}

	.br-tab-fav {
		width: 16px;
		height: 16px;
		border-radius: var(--nv-r-sm);
		object-fit: contain;
		flex-shrink: 0;
	}

	.br-tab-text {
		font: 500 12px/1.2 var(--nv-font-sans);
		color: var(--nv-text);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.br-tab-plus {
		display: inline-flex;
		align-items: center;
		color: var(--nv-text-3);
		padding-bottom: 8px;
	}

	.br-browser-body {
		height: 76px;
		background: var(--nv-surface);
	}

	.br-badge-canvas {
		position: relative;
		height: 132px;
		padding: 16px;
		display: grid;
		place-items: center;
		background: var(--nv-surface);
	}

	.br-badge-placeholder {
		font: 400 12px/1.4 var(--nv-font-sans);
		color: var(--nv-text-3);
	}

	.br-nomi-pill {
		position: absolute;
		right: 12px;
		bottom: 12px;
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 6px 10px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-text);
		color: var(--nv-bg);
		font: 600 11px/1 var(--nv-font-sans);
		box-shadow: var(--nv-shadow-sm);
	}

	.br-social-wrap {
		display: flex;
		flex-direction: column;
		gap: 12px;
		align-items: flex-end;
	}

	.br-social-card {
		width: 100%;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		overflow: hidden;
		box-shadow: var(--nv-shadow-sm);
	}

	.br-social-media {
		position: relative;
		aspect-ratio: 1200 / 630;
		background: var(--nv-surface-2);
		border-bottom: 1px solid var(--nv-border);
		display: grid;
		place-items: center;
		padding: 16px;
		overflow: hidden;
	}

	.br-social-img {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}

	.br-social-hero {
		font: 600 20px/1.2 var(--nv-font-sans);
		letter-spacing: -0.02em;
		color: var(--nv-text);
		text-align: center;
		max-width: 90%;
		overflow-wrap: anywhere;
	}

	.br-social-stamp {
		position: absolute;
		right: 12px;
		bottom: 12px;
		display: flex;
		flex-direction: column;
		align-items: flex-end;
		gap: 2px;
	}

	.br-social-stamp-top {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		font: 500 11px/1.2 var(--nv-font-sans);
		color: var(--nv-text-2);
	}

	.br-social-stamp-host {
		font: 400 10px/1.2 var(--nv-font-sans);
		color: var(--nv-text-3);
	}

	.br-social-meta {
		padding: 12px 16px;
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.br-social-title {
		font: 600 13px/1.3 var(--nv-font-sans);
		color: var(--nv-text);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.br-social-desc {
		margin: 0;
		font: 400 12px/1.45 var(--nv-font-sans);
		color: var(--nv-text-2);
		display: -webkit-box;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}

	.br-social-host {
		font: 400 11px/1.3 var(--nv-font-sans);
		color: var(--nv-text-3);
	}

	.br-chat-bubble {
		padding: 8px 14px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font: 500 12px/1.3 var(--nv-font-sans);
	}

	.br-swatches {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-wrap: wrap;
	}

	.br-swatch {
		width: 32px;
		height: 32px;
		padding: 4px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		display: grid;
		place-items: center;
		cursor: pointer;
		transition: border-color var(--nv-dur-fast) var(--nv-ease-out), transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.br-swatch[data-active='true'] {
		border-color: var(--nv-text);
		box-shadow: 0 0 0 1px var(--nv-text);
	}

	.br-swatch:active:not(:disabled) {
		transform: scale(0.95);
	}

	.br-swatch-dot {
		width: 100%;
		height: 100%;
		border-radius: var(--nv-r-pill);
		display: block;
	}

	.br-theme-window {
		margin-bottom: 16px;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-lg);
		background: var(--nv-bg);
		color: var(--nv-text);
		overflow: hidden;
		box-shadow: var(--nv-shadow-sm);
	}

	.br-theme-top {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 12px 16px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.br-theme-brand {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}

	.br-theme-dot {
		width: 10px;
		height: 10px;
		border-radius: var(--nv-r-pill);
		background: var(--br-accent, var(--nv-accent));
		flex-shrink: 0;
	}

	.br-theme-title {
		font: 600 12px/1.2 var(--nv-font-sans);
		color: var(--nv-text);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.br-theme-cta {
		padding: 4px 10px;
		border-radius: var(--nv-r-pill);
		background: var(--br-accent, var(--nv-accent));
		color: var(--nv-accent-ink);
		font: 600 11px/1.2 var(--nv-font-sans);
		flex-shrink: 0;
	}

	.br-theme-body {
		padding: 16px;
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.br-theme-card {
		padding: 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.br-theme-row {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.br-theme-pill {
		width: 24px;
		height: 8px;
		border-radius: var(--nv-r-pill);
		background: var(--br-accent, var(--nv-accent));
	}

	.br-theme-line {
		height: 8px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
	}

	.br-theme-line-lg {
		width: 68%;
	}

	.br-theme-line-md {
		width: 48%;
	}

	.br-theme-line-sm {
		width: 40%;
	}

	.br-toggle-card {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 12px 16px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-md);
		background: var(--nv-surface);
	}

	.br-toggle-copy {
		font: 500 13px/1.3 var(--nv-font-sans);
		color: var(--nv-text);
	}

	.br-upgrade-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 12px 16px;
		border-radius: var(--nv-r-md);
		background: var(--nv-surface-2);
	}

	.br-upgrade-meta {
		font: 500 12px/1.3 var(--nv-font-sans);
		color: var(--nv-text-2);
	}

	.br-foot {
		display: flex;
		justify-content: flex-end;
		padding-top: 8px;
		border-top: 1px solid var(--nv-border);
	}

	@container (max-width: 680px) {
		.br-grid,
		.br-loading-grid {
			grid-template-columns: 1fr;
			gap: 20px;
		}
	}

	@container (max-width: 440px) {
		.br-foot {
			display: grid;
			grid-template-columns: 1fr;
		}

		.br-foot :global(.nv-btn) {
			width: 100%;
		}
	}
</style>
