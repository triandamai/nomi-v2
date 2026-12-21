<script lang="ts">
	import { Check, Copy, ExternalLink, Image, Plus, RefreshCw, Trash2, Upload } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type { ProjectDomain, ProjectSeoInput } from '$lib/adapters/api';
	import { domainView, type OwnDomain } from '$lib/projects/domains';
	import type { SubdomainCheck } from '../workspace.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import Textarea from '$lib/ui/primitives/Textarea.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import { sanitizeUiError } from './plainError';

	export type DomainSeoPanelProps = {
		mode: 'domain' | 'seo';
		address?: ProjectDomain | null;
		ownDomains?: OwnDomain[];
		liveUrl?: string | null;
		timeZone?: string;
		renaming?: boolean;
		subdomainName?: string;
		subdomainCheck?: SubdomainCheck;
		savingSubdomain?: boolean;
		newDomain?: string;
		domainBusy?: string | null;
		domainError?: string | null;
		removingDomain?: string | null;
		loading?: boolean;
		onStartRenaming?: () => void;
		onCancelRenaming?: () => void;
		onSubdomainInput?: (value: string) => void;
		onPickSuggestion?: (value: string) => void;
		onSaveSubdomain?: () => void;
		onNewDomainInput?: (value: string) => void;
		onAddDomain?: (hostname: string) => void;
		onCheckDomain?: (hostname: string) => void;
		onMakePrimary?: (hostname: string) => void;
		onRequestRemoveDomain?: (hostname: string) => void;
		onConfirmRemoveDomain?: (hostname: string) => void;
		onCancelRemoveDomain?: () => void;
		seoTitle?: string;
		seoDescription?: string;
		seoOgTitle?: string;
		seoOgDescription?: string;
		seoOgImageUrl?: string;
		seoTwitterCard?: 'summary_large_image' | 'summary';
		fallbackTitle?: string;
		fallbackDescription?: string;
		previewHost?: string;
		canEditSeo?: boolean;
		seoSaving?: boolean;
		seoUploading?: boolean;
		onUploadSeoBanner?: (file: File) => void;
		onRemoveSeoBanner?: () => void;
		onSaveSeo?: (seo: ProjectSeoInput) => void;
		class?: string;
	};

	let {
		mode,
		address = null,
		ownDomains = [],
		liveUrl = null,
		timeZone,
		renaming = false,
		subdomainName = $bindable(''),
		subdomainCheck = { state: 'idle' },
		savingSubdomain = false,
		newDomain = $bindable(''),
		domainBusy = null,
		domainError = null,
		removingDomain = null,
		loading = false,
		onStartRenaming,
		onCancelRenaming,
		onSubdomainInput,
		onPickSuggestion,
		onSaveSubdomain,
		onNewDomainInput,
		onAddDomain,
		onCheckDomain,
		onMakePrimary,
		onRequestRemoveDomain,
		onConfirmRemoveDomain,
		onCancelRemoveDomain,
		seoTitle = $bindable(''),
		seoDescription = $bindable(''),
		seoOgTitle = $bindable(''),
		seoOgDescription = $bindable(''),
		seoOgImageUrl = $bindable(''),
		seoTwitterCard = $bindable<'summary_large_image' | 'summary'>('summary_large_image'),
		fallbackTitle = '',
		fallbackDescription = '',
		previewHost = 'your-app.nomi.app',
		canEditSeo = true,
		seoSaving = false,
		seoUploading = false,
		onUploadSeoBanner,
		onRemoveSeoBanner,
		onSaveSeo,
		class: className = '',
	}: DomainSeoPanelProps = $props();

	let copiedKey = $state<string | null>(null);
	let copyTimer: ReturnType<typeof setTimeout> | undefined;
	let fileInput = $state<HTMLInputElement>();
	let localBannerUrl = $state<string | null>(null);
	const bannerUrlId = $props.id();

	const baseSuffix = $derived(
		address?.base_domain ??
			(address?.hostname ? address.hostname.split('.').slice(1).join('.') : 'apps.nomi.build'),
	);

	const effectiveTitle = $derived(
		seoOgTitle.trim() || seoTitle.trim() || fallbackTitle || m.seo_title_placeholder(),
	);
	const effectiveDescription = $derived(
		seoOgDescription.trim() || seoDescription.trim() || fallbackDescription || m.seo_description_placeholder(),
	);
	const effectiveImage = $derived(localBannerUrl || seoOgImageUrl.trim());
	const isLargeCard = $derived(seoTwitterCard === 'summary_large_image');

	$effect(() => {
		if (seoOgImageUrl && localBannerUrl) {
			URL.revokeObjectURL(localBannerUrl);
			localBannerUrl = null;
		}
	});

	async function copyValue(key: string, value: string) {
		try {
			await navigator.clipboard.writeText(value);
			copiedKey = key;
			clearTimeout(copyTimer);
			copyTimer = setTimeout(() => {
				if (copiedKey === key) copiedKey = null;
			}, 1600);
		} catch {
			copiedKey = null;
		}
	}

	function handlePickFile(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		input.value = '';
		if (!file) return;
		if (localBannerUrl) URL.revokeObjectURL(localBannerUrl);
		localBannerUrl = URL.createObjectURL(file);
		onUploadSeoBanner?.(file);
	}

	function handleRemoveBanner() {
		if (localBannerUrl) {
			URL.revokeObjectURL(localBannerUrl);
			localBannerUrl = null;
		}
		seoOgImageUrl = '';
		onRemoveSeoBanner?.();
	}

	function handleSeoSubmit(event: SubmitEvent) {
		event.preventDefault();
		onSaveSeo?.({
			title: seoTitle.trim(),
			description: seoDescription.trim(),
			og_title: seoOgTitle.trim(),
			og_description: seoOgDescription.trim(),
			og_image_url: seoOgImageUrl.trim(),
			twitter_card: seoTwitterCard,
		});
	}

	function handleAddDomainSubmit(event: SubmitEvent) {
		event.preventDefault();
		const cleaned = newDomain.trim().toLowerCase();
		if (!cleaned) return;
		onAddDomain?.(cleaned);
	}

	function keyboardScroll(node: HTMLElement) {
		node.tabIndex = 0;
	}

	function checkedSegments(raw: string): string[] {
		return raw
			.split(/\s*·\s*/)
			.map((part) => part.trim())
			.filter(Boolean);
	}
</script>

<section
	class={`dm-root ${className}`.trim()}
	aria-label={mode === 'domain' ? m.workspace_domain() : m.seo_sheet_title()}
>
	{#if mode === 'domain'}
		{#if loading}
			<div class="dm-loading" role="status" aria-label={m.domain_checking()}>
				<Skeleton shape="card" height="84px" />
				<Skeleton shape="card" height="140px" />
			</div>
		{:else}
			{#if !address?.hostname}
				<StateBanner
					kind="empty"
					title={m.domain_none_title()}
					detail={m.domain_none_body()}
				/>
			{:else}
				<div class="dm-sec">
					<h3 class="dm-sec-title">{m.domain_addresses()}</h3>
					<div class="dm-card">
						<div class="dm-addr-row">
							<bdi class="dm-addr-host">{address.hostname}</bdi>
							<div class="dm-addr-end">
								{#if liveUrl}
									<Badge tone="accent" dot>{m.deploy_state_live()}</Badge>
								{/if}
								{#if address.can_edit && !renaming}
									<Button variant="secondary" size="sm" onclick={onStartRenaming}>
										<span>{m.domain_change()}</span>
									</Button>
								{/if}
								{#if address.url}
									<Button variant="ghost" size="sm" iconOnly href={address.url} target="_blank" ariaLabel={m.workspace_open_tab()}>
										<Icon icon={ExternalLink} size={14} />
									</Button>
								{/if}
							</div>
						</div>

						{#if address.pending_hostname}
							<div class="dm-addr-row">
								<bdi class="dm-addr-host">{address.pending_hostname}</bdi>
								<Badge tone="warn">{m.domain_next_publish()}</Badge>
							</div>
						{/if}

						{#if renaming}
							<div class="dm-rename-inline">
								<div class="dm-form-body">
									<div class="dm-sub-row">
										<Input
											label={m.domain_field()}
											bind:value={subdomainName}
											autocomplete="off"
											placeholder="warung-kopi"
											error={subdomainCheck.state === 'taken'
												? sanitizeUiError(subdomainCheck.message, m.domain_taken())
												: undefined}
											helper={subdomainCheck.state === 'checking'
												? m.domain_checking()
												: subdomainCheck.state === 'available'
													? m.domain_available()
													: undefined}
											oninput={(val) => onSubdomainInput?.(val)}
										/>
										<span class="dm-suffix">.{baseSuffix}</span>
									</div>

									{#if subdomainCheck.state === 'taken' && subdomainCheck.suggestions?.length}
										<div class="dm-suggest-wrap">
											<span class="dm-meta">{m.domain_free_instead()}</span>
											<div class="dm-suggest-row">
												{#each subdomainCheck.suggestions as suggestion (suggestion)}
													<button
														type="button"
														class="dm-suggest-chip"
														onclick={() => {
															subdomainName = suggestion;
															onPickSuggestion?.(suggestion);
														}}
													>
														{suggestion}
													</button>
												{/each}
											</div>
										</div>
									{/if}

									<p class="dm-note">{m.domain_rename_note()}</p>
								</div>

								<div class="dm-card-foot" data-count="2">
									<Button variant="ghost" size="sm" onclick={onCancelRenaming}>
										<span>{m.action_cancel()}</span>
									</Button>
									<Button
										variant="primary"
										size="sm"
										loading={savingSubdomain}
										disabled={!subdomainName.trim() || subdomainCheck.state === 'taken' || subdomainCheck.state === 'checking'}
										onclick={onSaveSubdomain}
									>
										<span>{m.domain_save()}</span>
									</Button>
								</div>
							</div>
						{/if}
					</div>
				</div>

				{#each ownDomains as own (own.hostname)}
					{@const shown = domainView(own, timeZone)}
					{@const checkedParts = checkedSegments(shown.checked)}
					{@const actionCount = 1 + (address.can_edit && shown.canMakePrimary ? 1 : 0) + (address.can_edit ? 1 : 0)}
					<section class="dm-card" aria-label={own.hostname}>
						<div class="dm-dns-head">
							<div class="dm-dns-titles">
								<bdi class="dm-addr-host">{own.hostname}</bdi>
								<span class="dm-dns-sub">{m.domain_registrar()}</span>
							</div>
							<div class="dm-addr-end">
								{#if own.primary}
									<Badge tone="neutral">{m.domain_primary_tag()}</Badge>
								{/if}
								<Badge tone={shown.state.tone === 'live' ? 'accent' : 'warn'} dot={shown.state.tone === 'live'}>
									{shown.state.label}
								</Badge>
							</div>
						</div>

						<div
							class="dm-table-wrap"
							data-nv-scroll=""
							role="region"
							aria-label={m.domain_registrar()}
							use:keyboardScroll
						>
							<table class="dm-table">
								<thead>
									<tr>
										<th scope="col">{m.domain_col_type()}</th>
										<th scope="col">{m.domain_col_name()}</th>
										<th scope="col">{m.domain_col_value()}</th>
										<th scope="col" class="dm-th-status">{m.domain_col_status()}</th>
									</tr>
								</thead>
								<tbody>
									{#each shown.records as rec (`${rec.type}:${rec.name}`)}
										{@const copyId = `${own.hostname}:${rec.type}:${rec.name}`}
										<tr data-dns-record="">
											<td class="dm-mono" data-cell="type">{rec.type}</td>
											<td class="dm-mono" data-cell="name">
												<span class="dm-col-label" aria-hidden="true">{m.domain_col_name()}</span>
												<span class="dm-name-text">{rec.name}</span>
											</td>
											<td class="dm-val-cell" data-cell="value">
												<span class="dm-col-label" aria-hidden="true">{m.domain_col_value()}</span>
												<div class="dm-val-inner">
													<bdi class="dm-mono dm-val-text">{rec.value}</bdi>
													<button
														type="button"
														class="dm-copy-btn"
														data-copied={copiedKey === copyId ? 'true' : undefined}
														aria-label={copiedKey === copyId ? m.copy_done() : m.dns_copy({ value: rec.value })}
														onclick={() => void copyValue(copyId, rec.value)}
													>
														<span class="dm-copy-stack" aria-hidden="true">
															<span class="dm-copy-glyph" data-shown={copiedKey !== copyId ? 'true' : undefined}>
																<Icon icon={Copy} size={14} />
															</span>
															<span class="dm-copy-glyph" data-shown={copiedKey === copyId ? 'true' : undefined}>
																<Icon icon={Check} size={14} />
															</span>
														</span>
													</button>
												</div>
											</td>
											<td class="dm-td-status" data-cell="status">
												<Badge tone={rec.found ? 'accent' : 'warn'} dot>
													{rec.found ? m.domain_found() : m.domain_waiting()}
												</Badge>
											</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>

						<div class="dm-dns-meta">
							{#if checkedParts.length}
								<div class="dm-checked-row">
									{#each checkedParts as part, index (`${part}-${index}`)}
										<span class="dm-meta">{part}</span>
									{/each}
								</div>
							{/if}
							<p class="dm-note">{shown.note}</p>
						</div>

						<div class="dm-card-foot" data-count={actionCount}>
							{#if address.can_edit}
								<div class="dm-foot-lead">
									<Button variant="ghost" size="sm" onclick={() => onRequestRemoveDomain?.(own.hostname)}>
										<Icon icon={Trash2} size={14} />
										<span>{m.domain_remove()}</span>
									</Button>
								</div>
							{/if}
							{#if address.can_edit && shown.canMakePrimary}
								<Button
									variant="secondary"
									size="sm"
									loading={domainBusy === `domainPrimary:${own.hostname}`}
									onclick={() => onMakePrimary?.(own.hostname)}
								>
									<span>{m.domain_make_primary()}</span>
								</Button>
							{/if}
							<Button
								variant="secondary"
								size="sm"
								loading={domainBusy === `domainCheck:${own.hostname}`}
								onclick={() => onCheckDomain?.(own.hostname)}
							>
								<Icon icon={RefreshCw} size={14} />
								<span>{m.domain_check_now()}</span>
							</Button>
						</div>
					</section>
				{/each}
			{/if}

			{#if address?.can_edit}
				<section class="dm-card" aria-labelledby="dm-own-domain-heading">
					<div class="dm-form-body">
						<div class="dm-card-head-copy">
							<h3 id="dm-own-domain-heading" class="dm-card-title">{m.domain_add_title()}</h3>
							<p class="dm-note">{liveUrl ? m.domain_add_body() : m.domain_add_live_first()}</p>
						</div>
						{#if liveUrl}
							<form onsubmit={handleAddDomainSubmit} class="dm-add-inline">
								<div class="dm-add-input-col">
									<Input
										name="hostname"
										label={m.domain_add_field()}
										bind:value={newDomain}
										placeholder="warungkopi.id"
										autocomplete="off"
										oninput={(val) => onNewDomainInput?.(val)}
									/>
								</div>
								<div class="dm-add-submit">
									<Button
										type="submit"
										variant="primary"
										size="md"
										loading={domainBusy?.startsWith('domainAdd:') ?? false}
										disabled={!newDomain.trim()}
									>
										<Icon icon={Plus} size={14} />
										<span>{m.domain_add()}</span>
									</Button>
								</div>
							</form>
						{/if}
					</div>
				</section>
			{/if}

			{#if domainError}
				<StateBanner
					kind="error"
					title={m.workspace_domain()}
					detail={sanitizeUiError(domainError, m.action_failed())}
				/>
			{/if}

			<Dialog
				open={removingDomain !== null}
				title={m.domain_remove_title({ hostname: removingDomain ?? '' })}
				subtitle={m.domain_remove_body()}
				size="sm"
				onclose={onCancelRemoveDomain}
			>
				<p class="dm-note">{m.domain_remove_body()}</p>
				{#snippet footer()}
					<div class="dm-dlg-foot" data-count="2">
						<Button variant="ghost" size="sm" onclick={onCancelRemoveDomain}>
							<span>{m.action_cancel()}</span>
						</Button>
						<Button
							variant="danger"
							size="sm"
							loading={domainBusy?.startsWith('domainRemove:') ?? false}
							onclick={() => removingDomain && onConfirmRemoveDomain?.(removingDomain)}
						>
							<span>{m.domain_remove()}</span>
						</Button>
					</div>
				{/snippet}
			</Dialog>
		{/if}
	{:else}
		<form class="dm-seo-form" onsubmit={handleSeoSubmit}>
			<div class="dm-sec">
				<h3 class="dm-sec-title">{m.seo_preview_label()}</h3>
				<p class="dm-note">{m.seo_preview_hint()}</p>

				{#if isLargeCard}
					<div class="dm-og-large">
						{#if effectiveImage}
							<img src={effectiveImage} alt="" class="dm-og-img-lg" />
						{:else}
							<div class="dm-og-placeholder-lg" aria-hidden="true">
								<Icon icon={Image} size={22} />
							</div>
						{/if}
						<div class="dm-og-copy">
							<span class="dm-og-host">{previewHost}</span>
							<span class="dm-og-title">{effectiveTitle}</span>
							<span class="dm-og-desc">{effectiveDescription}</span>
						</div>
					</div>
				{:else}
					<div class="dm-og-compact">
						{#if effectiveImage}
							<img src={effectiveImage} alt="" class="dm-og-img-sm" />
						{:else}
							<div class="dm-og-placeholder-sm" aria-hidden="true">
								<Icon icon={Image} size={20} />
							</div>
						{/if}
						<div class="dm-og-copy">
							<span class="dm-og-host">{previewHost}</span>
							<span class="dm-og-title">{effectiveTitle}</span>
							<span class="dm-og-desc">{effectiveDescription}</span>
						</div>
					</div>
				{/if}
			</div>

			<div class="dm-card">
				<div class="dm-form-body">
					<div class="dm-two-col">
						<Input
							label={m.seo_title_label()}
							bind:value={seoTitle}
							maxlength={120}
							disabled={!canEditSeo}
							placeholder={fallbackTitle || m.seo_title_placeholder()}
						/>
						<Input
							label={m.seo_og_title_label()}
							bind:value={seoOgTitle}
							maxlength={120}
							disabled={!canEditSeo}
							placeholder={m.seo_og_title_placeholder()}
						/>
					</div>

					<Textarea
						label={m.seo_description_label()}
						bind:value={seoDescription}
						rows={2}
						maxlength={320}
						disabled={!canEditSeo}
						placeholder={fallbackDescription || m.seo_description_placeholder()}
					/>

					<Textarea
						label={m.seo_og_description_label()}
						bind:value={seoOgDescription}
						rows={2}
						maxlength={320}
						disabled={!canEditSeo}
						placeholder={m.seo_og_description_placeholder()}
					/>

					<div class="dm-sec">
						<label class="dm-field-head" for={bannerUrlId}>{m.seo_banner_label()}</label>
						<span class="dm-meta">{m.seo_banner_hint()}</span>
						{#if canEditSeo}
							<div class="dm-banner-actions">
								{#if onUploadSeoBanner}
									<input
										bind:this={fileInput}
										type="file"
										accept="image/png,image/jpeg,image/webp,image/gif"
										class="dm-sr-only"
										onchange={handlePickFile}
									/>
									<Button
										variant="secondary"
										size="sm"
										loading={seoUploading}
										onclick={() => fileInput?.click()}
									>
										<Icon icon={Upload} size={13} />
										<span>{seoUploading ? m.seo_banner_uploading() : m.seo_banner_upload()}</span>
									</Button>
								{/if}
								{#if effectiveImage}
									<Button variant="ghost" size="sm" onclick={handleRemoveBanner}>
										<Icon icon={Trash2} size={13} />
										<span>{m.seo_banner_remove()}</span>
									</Button>
								{/if}
							</div>
						{/if}
						<Input
							id={bannerUrlId}
							bind:value={seoOgImageUrl}
							inputmode="url"
							maxlength={2048}
							disabled={!canEditSeo}
							placeholder={m.seo_banner_url_placeholder()}
						/>
					</div>

					<div class="dm-card-mode-row">
						<span class="dm-field-head">{m.seo_card_label()}</span>
						<Segmented
							ariaLabel={m.seo_card_label()}
							size="md"
							value={seoTwitterCard}
							options={[
								{ value: 'summary_large_image', label: m.seo_card_large() },
								{ value: 'summary', label: m.seo_card_summary() },
							]}
							onchange={(val) => {
								if (canEditSeo) seoTwitterCard = val === 'summary' ? 'summary' : 'summary_large_image';
							}}
						/>
					</div>
				</div>

				{#if onSaveSeo && canEditSeo}
					<div class="dm-card-foot" data-count="1">
						<Button type="submit" variant="primary" size="sm" loading={seoSaving}>
							<span>{seoSaving ? m.seo_saving() : m.seo_save()}</span>
						</Button>
					</div>
				{/if}
			</div>
		</form>
	{/if}
</section>

<style>
	.dm-root {
		container-type: inline-size;
		display: flex;
		width: 100%;
		max-width: 960px;
		min-width: 0;
		flex-direction: column;
		gap: 20px;
		color: var(--nv-text);
		font-family: var(--nv-font-sans);
	}

	.dm-loading {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.dm-sec {
		display: flex;
		flex-direction: column;
		gap: 8px;
		min-width: 0;
	}

	.dm-sec-title {
		margin: 0;
		font-size: var(--nv-text-body);
		font-weight: 500;
		line-height: 1.35;
		color: var(--nv-text-2);
	}

	.dm-card {
		display: flex;
		flex-direction: column;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.dm-addr-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 16px;
		border-block-end: 1px solid var(--nv-border);
	}

	.dm-addr-row:last-child {
		border-block-end: 0;
	}

	.dm-addr-host {
		min-width: 0;
		font-family: var(--nv-font-sans);
		font-size: var(--nv-text-body);
		font-weight: 500;
		line-height: 1.4;
		color: var(--nv-text);
		overflow-wrap: anywhere;
	}

	.dm-addr-end {
		display: inline-flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
	}

	.dm-rename-inline {
		border-block-start: 1px solid var(--nv-border);
	}

	.dm-dns-head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 16px;
		border-block-end: 1px solid var(--nv-border);
	}

	.dm-dns-titles {
		display: flex;
		flex-direction: column;
		gap: 4px;
		min-width: 0;
	}

	.dm-dns-sub {
		font-size: var(--nv-text-meta);
		line-height: 1.4;
		color: var(--nv-text-3);
	}

	.dm-table-wrap {
		width: 100%;
		overflow-x: auto;
		overscroll-behavior: contain;
		touch-action: pan-x pan-y;
	}

	.dm-table {
		width: 100%;
		border-collapse: collapse;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
	}

	.dm-table th,
	.dm-table td {
		padding: 12px 16px;
		text-align: start;
		border-block-end: 1px solid var(--nv-border);
		white-space: nowrap;
	}

	.dm-table th {
		background: var(--nv-surface-2);
		color: var(--nv-text-3);
		font-weight: 500;
		line-height: 1.35;
	}

	.dm-table th.dm-th-status,
	.dm-table td.dm-td-status {
		text-align: end;
	}

	.dm-mono {
		font-family: var(--nv-font-mono);
		font-size: var(--nv-text-meta);
		color: var(--nv-text);
	}

	.dm-col-label {
		display: none;
	}

	.dm-val-cell {
		min-width: 0;
	}

	.dm-val-inner {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.dm-val-text,
	.dm-name-text {
		min-width: 0;
	}

	.dm-copy-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		flex-shrink: 0;
		border-radius: var(--nv-r-xs);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	.dm-copy-btn[data-copied='true'] {
		border-color: var(--nv-accent);
		color: var(--nv-accent-text);
	}

	.dm-copy-stack {
		display: grid;
		place-items: center;
	}

	.dm-copy-glyph {
		grid-area: 1 / 1;
		display: inline-flex;
		opacity: 0;
		transition: opacity var(--nv-dur-base) var(--nv-ease-out);
	}

	.dm-copy-glyph[data-shown='true'] {
		opacity: 1;
	}

	.dm-dns-meta {
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding: 12px 16px;
	}

	.dm-checked-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 4px 12px;
	}

	.dm-meta {
		font-size: var(--nv-text-meta);
		line-height: 1.45;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.dm-note {
		margin: 0;
		max-width: 64ch;
		font-size: var(--nv-text-meta);
		line-height: 1.5;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.dm-card-head-copy {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.dm-card-title {
		margin: 0;
		font-size: var(--nv-text-body);
		font-weight: 500;
		line-height: 1.35;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.dm-form-body {
		display: flex;
		flex-direction: column;
		gap: 16px;
		padding: 16px;
	}

	.dm-add-inline {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-end;
		gap: 12px;
	}

	.dm-add-input-col {
		flex: 1 1 280px;
		max-width: 440px;
		min-width: 0;
	}

	.dm-add-submit {
		display: flex;
		flex-shrink: 0;
	}

	.dm-sub-row {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-end;
		gap: 8px;
	}

	.dm-sub-row > :global(.nv-field) {
		flex: 1;
		min-width: 180px;
	}

	.dm-suffix {
		display: inline-flex;
		align-items: center;
		min-height: 36px;
		padding-inline: 12px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		font-family: var(--nv-font-mono);
		font-size: var(--nv-text-meta);
		color: var(--nv-text-2);
	}

	.dm-suggest-wrap {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.dm-suggest-row {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	.dm-suggest-chip {
		display: inline-flex;
		align-items: center;
		min-height: 32px;
		padding-inline: 12px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		color: var(--nv-text);
		font-family: var(--nv-font-mono);
		font-size: var(--nv-text-meta);
		cursor: pointer;
		touch-action: manipulation;
	}

	.dm-card-foot,
	.dm-dlg-foot {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
		width: 100%;
	}

	.dm-card-foot {
		padding: 12px 16px;
		border-block-start: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
	}

	.dm-foot-lead {
		margin-inline-end: auto;
	}

	.dm-seo-form {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.dm-og-large,
	.dm-og-compact {
		display: flex;
		width: 100%;
		max-width: 480px;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.dm-og-large {
		flex-direction: column;
	}

	.dm-og-img-lg,
	.dm-og-placeholder-lg {
		width: 100%;
		aspect-ratio: 16 / 9;
		object-fit: cover;
		background: var(--nv-surface-2);
		outline: 1px solid var(--nv-img-outline);
		outline-offset: -1px;
	}

	.dm-og-placeholder-lg,
	.dm-og-placeholder-sm {
		display: flex;
		align-items: center;
		justify-content: center;
		color: var(--nv-text-3);
	}

	.dm-og-img-sm,
	.dm-og-placeholder-sm {
		width: 104px;
		height: 92px;
		flex-shrink: 0;
		object-fit: cover;
		background: var(--nv-surface-2);
		outline: 1px solid var(--nv-img-outline);
		outline-offset: -1px;
	}

	.dm-og-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		justify-content: center;
		gap: 4px;
		padding: 12px 16px;
		border-block-start: 1px solid var(--nv-border);
	}

	.dm-og-compact .dm-og-copy {
		border-block-start: 0;
		border-inline-start: 1px solid var(--nv-border);
	}

	.dm-og-host {
		font-family: var(--nv-font-sans);
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.dm-og-title {
		font-size: var(--nv-text-body);
		font-weight: 500;
		line-height: 1.35;
		color: var(--nv-text);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.dm-og-desc {
		font-size: var(--nv-text-meta);
		line-height: 1.45;
		color: var(--nv-text-2);
		display: -webkit-box;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}

	.dm-two-col {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 12px;
	}

	.dm-field-head {
		font-size: var(--nv-text-meta);
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.dm-banner-actions {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	.dm-card-mode-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	.dm-sr-only {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip: rect(0 0 0 0);
		white-space: nowrap;
	}

	@media (prefers-reduced-motion: no-preference) {
		.dm-copy-glyph {
			transform: scale(0.45);
			filter: blur(3px);
			transition:
				opacity var(--nv-dur-base) var(--nv-ease-out),
				transform var(--nv-dur-base) var(--nv-ease-out),
				filter var(--nv-dur-base) var(--nv-ease-out);
		}

		.dm-copy-glyph[data-shown='true'] {
			transform: scale(1);
			filter: blur(0);
		}
	}

	@media (hover: hover) and (pointer: fine) {
		.dm-copy-btn:hover,
		.dm-suggest-chip:hover {
			background: var(--nv-surface-hover);
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
		}
	}

	.dm-root :global(.nv-badge[data-tone='warn']) {
		background: var(--nv-warn-soft);
		color: var(--nv-warn);
	}

	.dm-root :global(.nv-btn[data-variant='primary']:disabled) {
		background: var(--nv-surface-2);
		border-color: var(--nv-border);
		color: var(--nv-text-3);
		opacity: 1;
	}

	:global([data-nv-root][data-theme='dark']) .dm-root :global(.nv-seg-opt[data-active='true']) {
		background: var(--nv-surface-2);
		border-color: var(--nv-border-strong);
		color: var(--nv-text);
		box-shadow: var(--nv-specular);
	}

	@media (max-width: 640px) {
		.dm-root :global(.nv-input),
		.dm-root :global(.nv-ta) {
			font-size: 16px;
		}
	}

	@container (max-width: 520px) {
		.dm-two-col {
			grid-template-columns: minmax(0, 1fr);
		}

		.dm-table-wrap {
			overflow-x: visible;
		}

		.dm-table,
		.dm-table tbody {
			display: block;
			width: 100%;
		}

		.dm-table thead {
			display: none;
		}

		.dm-table tbody {
			display: flex;
			flex-direction: column;
			gap: 8px;
			padding: 12px 16px;
		}

		.dm-table tr {
			display: grid;
			grid-template-columns: minmax(0, 1fr) auto;
			grid-template-areas:
				'type status'
				'name name'
				'value value';
			align-items: center;
			gap: 8px;
			padding: 12px;
			border-radius: var(--nv-r-md);
			border: 1px solid var(--nv-border);
			background: var(--nv-bg);
		}

		.dm-table td {
			padding: 0;
			border-block-end: 0;
			white-space: normal;
			min-width: 0;
		}

		.dm-table td[data-cell='type'] {
			grid-area: type;
			justify-self: start;
			display: inline-flex;
			align-items: center;
			padding: 4px 8px;
			border-radius: var(--nv-r-xs);
			border: 1px solid var(--nv-border);
			background: var(--nv-surface-2);
			font-size: var(--nv-text-meta);
			font-weight: 500;
		}

		.dm-table td[data-cell='status'] {
			grid-area: status;
			justify-self: end;
			text-align: end;
		}

		.dm-table td[data-cell='name'] {
			grid-area: name;
			display: flex;
			flex-direction: column;
			gap: 4px;
		}

		.dm-table td[data-cell='value'] {
			grid-area: value;
			display: flex;
			flex-direction: column;
			gap: 4px;
		}

		.dm-col-label {
			display: block;
			font-family: var(--nv-font-sans);
			font-size: var(--nv-text-meta);
			font-weight: 500;
			color: var(--nv-text-3);
		}

		.dm-val-inner {
			justify-content: space-between;
			width: 100%;
			min-width: 0;
		}

		.dm-val-text,
		.dm-name-text {
			flex: 1;
			overflow-wrap: anywhere;
		}

		.dm-copy-btn {
			width: 40px;
			height: 40px;
			min-width: 40px;
			min-height: 40px;
			border-radius: var(--nv-r-sm);
			border-color: var(--nv-border-strong);
			background: var(--nv-surface);
		}
	}

	@container (max-width: 440px) {
		.dm-root :global(.nv-input),
		.dm-root :global(.nv-ta) {
			font-size: 16px;
		}

		.dm-add-inline {
			flex-direction: column;
			align-items: stretch;
		}

		.dm-add-input-col {
			flex: 0 0 auto;
			max-width: none;
		}

		.dm-add-submit {
			width: 100%;
		}

		.dm-add-submit :global(.nv-btn) {
			width: 100%;
			min-height: 44px;
			height: auto;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
		}

		.dm-sub-row {
			flex-direction: column;
			align-items: stretch;
		}

		.dm-sub-row > :global(.nv-field) {
			min-width: 0;
		}

		.dm-suffix {
			align-self: flex-start;
			max-width: 100%;
			overflow-wrap: anywhere;
		}

		.dm-copy-btn {
			width: 44px;
			height: 44px;
			min-width: 44px;
			min-height: 44px;
			border-radius: var(--nv-r-md);
		}

		.dm-suggest-chip {
			min-height: 44px;
		}

		.dm-foot-lead {
			margin-inline-end: 0;
		}

		.dm-card-foot[data-count='1'] {
			display: grid;
			grid-template-columns: minmax(0, 1fr);
		}

		.dm-card-foot[data-count='2'],
		.dm-dlg-foot[data-count='2'] {
			display: grid;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
		}

		.dm-card-foot[data-count='3'] {
			display: grid;
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.dm-card-foot[data-count='3'] > :global(:last-child) {
			grid-column: 1 / -1;
		}

		.dm-card-foot :global(.nv-btn),
		.dm-dlg-foot :global(.nv-btn),
		.dm-banner-actions :global(.nv-btn) {
			width: 100%;
			min-height: 44px;
			height: auto;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
		}

		.dm-addr-end {
			width: 100%;
			justify-content: flex-end;
		}

		.dm-addr-end :global(.nv-btn[data-icon-only='true']) {
			min-width: 44px;
			min-height: 44px;
			width: 44px;
			height: 44px;
			border-radius: var(--nv-r-md);
		}

		.dm-addr-end :global(.nv-btn:not([data-icon-only='true'])) {
			min-height: 44px;
			height: auto;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
		}

		.dm-root :global(.nv-seg-opt) {
			min-height: 44px;
			height: auto;
			font-size: var(--nv-text-control);
		}
	}
</style>
