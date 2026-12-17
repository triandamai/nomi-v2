<script lang="ts">
	import '$lib/ui/tokens.css';
	import { Check, ExternalLink, FileText, Globe, Layers, Pencil, Plus, RefreshCw, Sparkles, Trash2 } from '@lucide/svelte';
	import { invalidate } from '$app/navigation';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { pageAction } from '$lib/pageAction';
	import { dayMonth } from '$lib/settings/profile';
	import { phoneView } from '$lib/phone.svelte';
	import type { GenUiSourceDetail, GenUiSourceKind, GenUiSourceSummary } from '$lib/server/genUiSources';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import PhoneBackBar from '$lib/ds/chrome/PhoneBackBar.svelte';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Card from '$lib/ui/primitives/Card.svelte';
	import Checkbox from '$lib/ui/primitives/Checkbox.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Textarea from '$lib/ui/primitives/Textarea.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';

	let { data } = $props();

	const PATH = '/settings/gen-ui';
	const language = getLocale();
	const guess = () => data.phone;
	const phone = phoneView(guess());

	let selectedId = $derived<string | null>(data.selected_id);
	let busySelect = $state<string | null>(null);
	let busyRefresh = $state<string | null>(null);
	let busyDelete = $state<string | null>(null);
	let actionError = $state<string | null>(null);

	let addOpen = $state(false);
	let addKind = $state<GenUiSourceKind>('llms_txt');
	let addName = $state('');
	let addUrl = $state('');
	let addContent = $state('');
	let addSelectNow = $state(true);
	let addSubmitting = $state(false);
	let addFieldError = $state<{ field?: string; message: string } | null>(null);

	let editOpen = $state(false);
	let editLoading = $state(false);
	let editDetail = $state<GenUiSourceDetail | null>(null);
	let editName = $state('');
	let editUrl = $state('');
	let editContent = $state('');
	let editSubmitting = $state(false);
	let editFieldError = $state<{ field?: string; message: string } | null>(null);

	let deleteTarget = $state<GenUiSourceSummary | null>(null);

	const kindOptions = $derived([
		{ value: 'markdown', label: m.gen_ui_kind_markdown() },
		{ value: 'url', label: m.gen_ui_kind_url() },
		{ value: 'llms_txt', label: m.gen_ui_kind_llms_txt() },
	]);

	const kindLabel = (kind: GenUiSourceKind) =>
		kind === 'markdown' ? m.gen_ui_kind_markdown() : kind === 'url' ? m.gen_ui_kind_url() : m.gen_ui_kind_llms_txt();

	const kindTone = (kind: GenUiSourceKind): 'neutral' | 'accent' | 'violet' =>
		kind === 'llms_txt' ? 'violet' : kind === 'url' ? 'accent' : 'neutral';

	const formatBytes = (bytes: number) => {
		if (bytes < 1024) return `${bytes} B`;
		return `${(bytes / 1024).toFixed(1)} KB`;
	};

	const formatDate = (iso: string) => dayMonth(new Date(iso), language);

	const addContentBytes = $derived(new TextEncoder().encode(addContent.trim()).length);
	const editContentBytes = $derived(new TextEncoder().encode(editContent.trim()).length);
	const maxKb = $derived(Math.round(data.max_content_bytes / 1024));
	const atLimit = $derived(data.sources.length >= data.max_sources);

	function openAdd(kind: GenUiSourceKind = 'llms_txt') {
		addKind = kind;
		addName = '';
		addUrl = '';
		addContent = '';
		addSelectNow = true;
		addFieldError = null;
		addOpen = true;
	}

	async function submitAdd(event: SubmitEvent) {
		event.preventDefault();
		addFieldError = null;
		const trimmedName = addName.trim();
		if (!trimmedName) {
			addFieldError = { field: 'name', message: m.gen_ui_err_name_required() };
			return;
		}
		if (addKind === 'markdown') {
			if (!addContent.trim()) {
				addFieldError = { field: 'content', message: m.gen_ui_err_content_required() };
				return;
			}
		} else if (!addUrl.trim()) {
			addFieldError = { field: 'source_url', message: m.gen_ui_err_invalid_url() };
			return;
		}

		addSubmitting = true;
		const payload: Record<string, string> = {
			name: trimmedName,
			kind: addKind,
			select: String(addSelectNow),
		};
		if (addKind === 'markdown') payload.content = addContent;
		else payload.source_url = addUrl.trim();

		const result = await pageAction(PATH, 'create', payload);
		addSubmitting = false;
		if (!result.ok) {
			addFieldError = { field: result.field, message: result.message || m.action_failed() };
			return;
		}
		addOpen = false;
		toasts.show({ kind: 'success', title: m.gen_ui_saved() });
		await invalidate('app:gen-ui');
	}

	async function chooseSource(targetId: string | null) {
		if (busySelect !== null) return;
		const previous = selectedId;
		selectedId = targetId;
		busySelect = targetId ?? '__default__';
		actionError = null;
		const result = await pageAction(PATH, 'select', { source_id: targetId ?? '' });
		busySelect = null;
		if (!result.ok) {
			selectedId = previous;
			actionError = result.message || m.action_failed();
			toasts.show({ kind: 'error', title: m.action_failed(), detail: actionError });
			return;
		}
		toasts.show({
			kind: 'success',
			title: targetId ? m.gen_ui_selected_toast() : m.gen_ui_default_toast(),
		});
		await invalidate('app:gen-ui');
	}

	async function refreshSource(source: GenUiSourceSummary) {
		busyRefresh = source.id;
		actionError = null;
		const result = await pageAction(PATH, 'refresh', { id: source.id });
		busyRefresh = null;
		if (!result.ok) {
			actionError = result.message || m.gen_ui_err_fetch_failed();
			toasts.show({ kind: 'error', title: m.gen_ui_refresh_failed(), detail: actionError });
			return;
		}
		toasts.show({ kind: 'success', title: m.gen_ui_refreshed() });
		await invalidate('app:gen-ui');
	}

	async function openEdit(source: GenUiSourceSummary) {
		editOpen = true;
		editLoading = true;
		editDetail = null;
		editFieldError = null;
		const result = await pageAction(PATH, 'loadDetail', { id: source.id });
		editLoading = false;
		if (!result.ok || !result.data.detail) {
			editOpen = false;
			toasts.show({ kind: 'error', title: m.action_failed(), detail: result.ok ? '' : result.message });
			return;
		}
		const detail = result.data.detail as GenUiSourceDetail;
		editDetail = detail;
		editName = detail.name;
		editUrl = detail.source_url ?? '';
		editContent = detail.content;
	}

	async function submitEdit(event: SubmitEvent) {
		event.preventDefault();
		if (!editDetail) return;
		editFieldError = null;
		const trimmedName = editName.trim();
		if (!trimmedName) {
			editFieldError = { field: 'name', message: m.gen_ui_err_name_required() };
			return;
		}
		const payload: Record<string, string> = { id: editDetail.id, name: trimmedName };
		if (editDetail.kind === 'markdown') {
			if (!editContent.trim()) {
				editFieldError = { field: 'content', message: m.gen_ui_err_content_required() };
				return;
			}
			payload.content = editContent;
		} else {
			if (!editUrl.trim()) {
				editFieldError = { field: 'source_url', message: m.gen_ui_err_invalid_url() };
				return;
			}
			payload.source_url = editUrl.trim();
		}

		editSubmitting = true;
		const result = await pageAction(PATH, 'update', payload);
		editSubmitting = false;
		if (!result.ok) {
			editFieldError = { field: result.field, message: result.message || m.action_failed() };
			return;
		}
		editOpen = false;
		toasts.show({ kind: 'success', title: m.gen_ui_updated() });
		await invalidate('app:gen-ui');
	}

	async function confirmDelete() {
		if (!deleteTarget) return;
		const id = deleteTarget.id;
		busyDelete = id;
		const result = await pageAction(PATH, 'remove', { id });
		busyDelete = null;
		deleteTarget = null;
		if (!result.ok) {
			toasts.show({ kind: 'error', title: m.action_failed(), detail: result.message });
			return;
		}
		toasts.show({ kind: 'success', title: m.gen_ui_deleted() });
		await invalidate('app:gen-ui');
	}
</script>

<svelte:head><title>{m.settings_gen_ui()} · {m.app_name()}</title></svelte:head>

<div class="gu-root" data-nv-root data-theme={data.theme}>
	{#if phone.current}
		<PhoneBackBar label={m.nav_you()} href="/settings" />
	{/if}

	<div class="gu-scroll">
		<div class="gu-page">
			<header class="gu-header">
				<div class="gu-heading">
					<h1 class="gu-title">{m.settings_gen_ui()}</h1>
					<p class="gu-subtitle">{m.gen_ui_subtitle()}</p>
				</div>
				<div class="gu-header-actions">
					<Button variant="primary" size="md" disabled={atLimit} onclick={() => openAdd('llms_txt')}>
						<Icon icon={Plus} size={15} />
						<span>{m.gen_ui_add()}</span>
					</Button>
				</div>
			</header>

			{#if actionError}
				<StateBanner
					kind="error"
					title={m.action_failed()}
					detail={actionError}
					actionLabel={m.gen_ui_dismiss()}
					onAction={() => (actionError = null)}
				/>
			{/if}

			<section class="gu-section" aria-labelledby="gu-active-heading">
				<div class="gu-section-head">
					<h2 id="gu-active-heading" class="gu-section-title">{m.gen_ui_active_heading()}</h2>
					<span class="gu-count">{m.gen_ui_count({ count: data.sources.length, max: data.max_sources })}</span>
				</div>

				<div class="gu-list" role="radiogroup" aria-label={m.gen_ui_active_heading()}>
					<Card padding="md">
						<div class="gu-row" data-selected={selectedId === null}>
							<button
								type="button"
								role="radio"
								aria-checked={selectedId === null}
								class="gu-radio-btn"
								disabled={busySelect !== null}
								onclick={() => chooseSource(null)}
							>
								<span class="gu-radio-dot" data-checked={selectedId === null} aria-hidden="true">
									{#if selectedId === null}
										<Icon icon={Check} size={12} />
									{/if}
								</span>
								<span class="gu-row-copy">
									<span class="gu-row-top">
										<span class="gu-row-name">{m.gen_ui_default_name()}</span>
										{#if selectedId === null}
											<Badge tone="accent" dot>{m.gen_ui_active_badge()}</Badge>
										{/if}
									</span>
									<span class="gu-row-desc">{m.gen_ui_default_desc()}</span>
								</span>
							</button>
						</div>
					</Card>

					{#each data.sources as source (source.id)}
						{@const isSelected = selectedId === source.id}
						<Card padding="md">
							<div class="gu-source" data-selected={isSelected}>
								<div class="gu-source-top">
									<button
										type="button"
										role="radio"
										aria-checked={isSelected}
										class="gu-radio-btn"
										disabled={busySelect !== null}
										onclick={() => chooseSource(source.id)}
									>
										<span class="gu-radio-dot" data-checked={isSelected} aria-hidden="true">
											{#if isSelected}
												<Icon icon={Check} size={12} />
											{/if}
										</span>
										<span class="gu-row-copy">
											<span class="gu-row-top">
												<span class="gu-row-name">{source.name}</span>
												<Badge tone={kindTone(source.kind)}>{kindLabel(source.kind)}</Badge>
												{#if isSelected}
													<Badge tone="accent" dot>{m.gen_ui_active_badge()}</Badge>
												{/if}
											</span>
											<span class="gu-meta">
												<span>{formatBytes(source.content_bytes)}</span>
												<span aria-hidden="true">·</span>
												{#if source.fetched_at}
													<span>{m.gen_ui_fetched_on({ date: formatDate(source.fetched_at) })}</span>
												{:else}
													<span>{m.gen_ui_updated_on({ date: formatDate(source.updated_at) })}</span>
												{/if}
											</span>
										</span>
									</button>

									<div class="gu-source-actions">
										{#if source.kind !== 'markdown'}
											<Button
												variant="secondary"
												size="sm"
												disabled={busyRefresh === source.id}
												onclick={() => refreshSource(source)}
											>
												<Icon icon={RefreshCw} size={13} />
												<span>{busyRefresh === source.id ? m.gen_ui_refreshing() : m.gen_ui_refresh()}</span>
											</Button>
										{/if}
										<Button variant="secondary" size="sm" onclick={() => openEdit(source)}>
											<Icon icon={Pencil} size={13} />
											<span>{m.gen_ui_edit()}</span>
										</Button>
										<Button
											variant="ghost"
											size="sm"
											iconOnly
											ariaLabel={m.gen_ui_remove_aria({ name: source.name })}
											disabled={busyDelete === source.id}
											onclick={() => (deleteTarget = source)}
										>
											<Icon icon={Trash2} size={14} />
										</Button>
									</div>
								</div>

								{#if source.source_url}
									<a
										class="gu-url"
										href={source.source_url}
										target="_blank"
										rel="noopener noreferrer"
									>
										<Icon icon={source.kind === 'llms_txt' ? Sparkles : Globe} size={13} />
										<span class="gu-url-text">{source.source_url}</span>
										<Icon icon={ExternalLink} size={12} />
									</a>
								{/if}

								{#if source.preview}
									<pre class="gu-preview">{source.preview}</pre>
								{/if}
							</div>
						</Card>
					{/each}
				</div>

				{#if data.sources.length === 0}
					<StateBanner
						kind="empty"
						title={m.gen_ui_empty_title()}
						detail={m.gen_ui_empty_desc()}
						actionLabel={m.gen_ui_add()}
						onAction={() => openAdd('llms_txt')}
					/>
				{/if}
			</section>

			<section aria-label={m.gen_ui_sources_guide_heading()}>
				<Card padding="md">
					<div class="gu-tips-grid">
						<div class="gu-tip">
							<span class="gu-tip-icon" aria-hidden="true"><Icon icon={FileText} size={15} /></span>
							<div>
								<h3 class="gu-tip-title">{m.gen_ui_kind_markdown()}</h3>
								<p class="gu-tip-desc">{m.gen_ui_tip_markdown()}</p>
							</div>
						</div>
						<div class="gu-tip">
							<span class="gu-tip-icon" aria-hidden="true"><Icon icon={Globe} size={15} /></span>
							<div>
								<h3 class="gu-tip-title">{m.gen_ui_kind_url()}</h3>
								<p class="gu-tip-desc">{m.gen_ui_tip_url()}</p>
							</div>
						</div>
						<div class="gu-tip">
							<span class="gu-tip-icon" aria-hidden="true"><Icon icon={Layers} size={15} /></span>
							<div>
								<h3 class="gu-tip-title">{m.gen_ui_kind_llms_txt()}</h3>
								<p class="gu-tip-desc">{m.gen_ui_tip_llms_txt()}</p>
							</div>
						</div>
					</div>
				</Card>
			</section>
		</div>
	</div>

	<Dialog bind:open={addOpen} title={m.gen_ui_add_title()} size="lg">
		<form id="gu-add-form" class="gu-form" onsubmit={submitAdd} novalidate>
			<div class="gu-form-field">
				<span class="gu-form-label">{m.gen_ui_kind_label()}</span>
				<Segmented
					options={kindOptions}
					value={addKind}
					ariaLabel={m.gen_ui_kind_label()}
					onchange={(next) => {
						addKind = next as GenUiSourceKind;
						addFieldError = null;
					}}
				/>
			</div>

			<Input
				name="name"
				label={m.gen_ui_name_label()}
				placeholder={m.gen_ui_name_placeholder()}
				bind:value={addName}
				error={addFieldError?.field === 'name' ? addFieldError.message : undefined}
			/>

			{#if addKind === 'markdown'}
				<div class="gu-form-field">
					<Textarea
						name="content"
						label={m.gen_ui_markdown_label()}
						placeholder={m.gen_ui_markdown_placeholder()}
						rows={10}
						bind:value={addContent}
						error={addFieldError?.field === 'content' ? addFieldError.message : undefined}
					/>
					<span class="gu-hint">{formatBytes(addContentBytes)} / {maxKb} KB</span>
				</div>
			{:else}
				<div class="gu-form-field">
					<Input
						name="source_url"
						inputmode="url"
						label={addKind === 'llms_txt' ? m.gen_ui_llms_url_label() : m.gen_ui_url_label()}
						placeholder={addKind === 'llms_txt' ? m.gen_ui_llms_url_placeholder() : m.gen_ui_url_placeholder()}
						bind:value={addUrl}
						error={addFieldError?.field === 'source_url' ? addFieldError.message : undefined}
					/>
					<span class="gu-hint">
						{addKind === 'llms_txt' ? m.gen_ui_llms_url_hint({ maxKb }) : m.gen_ui_url_hint({ maxKb })}
					</span>
				</div>
			{/if}

			<Checkbox bind:checked={addSelectNow} label={m.gen_ui_select_now()} />

			{#if addFieldError && !addFieldError.field}
				<StateBanner kind="error" title={m.action_failed()} detail={addFieldError.message} />
			{/if}
		</form>

		{#snippet footer()}
			<Button variant="ghost" size="md" onclick={() => (addOpen = false)} disabled={addSubmitting}>
				{m.gen_ui_cancel()}
			</Button>
			<Button variant="primary" size="md" type="submit" disabled={addSubmitting} onclick={() => {
				const form = document.getElementById('gu-add-form') as HTMLFormElement | null;
				form?.requestSubmit();
			}}>
				{addSubmitting ? (addKind === 'markdown' ? m.gen_ui_saving() : m.gen_ui_fetching()) : m.gen_ui_save_source()}
			</Button>
		{/snippet}
	</Dialog>

	<Dialog bind:open={editOpen} title={m.gen_ui_edit_title()} size="lg">
		{#if editLoading}
			<StateBanner kind="loading" />
		{:else if editDetail}
			<form id="gu-edit-form" class="gu-form" onsubmit={submitEdit} novalidate>
				<div class="gu-edit-badges">
					<Badge tone={kindTone(editDetail.kind)}>{kindLabel(editDetail.kind)}</Badge>
					<span class="gu-hint">{formatBytes(editDetail.kind === 'markdown' ? editContentBytes : editDetail.content_bytes)}</span>
				</div>

				<Input
					name="name"
					label={m.gen_ui_name_label()}
					bind:value={editName}
					error={editFieldError?.field === 'name' ? editFieldError.message : undefined}
				/>

				{#if editDetail.kind === 'markdown'}
					<div class="gu-form-field">
						<Textarea
							name="content"
							label={m.gen_ui_markdown_label()}
							rows={12}
							bind:value={editContent}
							error={editFieldError?.field === 'content' ? editFieldError.message : undefined}
						/>
						<span class="gu-hint">{formatBytes(editContentBytes)} / {maxKb} KB</span>
					</div>
				{:else}
					<div class="gu-form-field">
						<Input
							name="source_url"
							inputmode="url"
							label={editDetail.kind === 'llms_txt' ? m.gen_ui_llms_url_label() : m.gen_ui_url_label()}
							bind:value={editUrl}
							error={editFieldError?.field === 'source_url' ? editFieldError.message : undefined}
						/>
						<span class="gu-hint">{m.gen_ui_edit_url_hint()}</span>
					</div>
					<div class="gu-form-field">
						<span class="gu-form-label">{m.gen_ui_cached_label()}</span>
						<pre class="gu-cached-full">{editDetail.content}</pre>
					</div>
				{/if}

				{#if editFieldError && !editFieldError.field}
					<StateBanner kind="error" title={m.action_failed()} detail={editFieldError.message} />
				{/if}
			</form>
		{/if}

		{#snippet footer()}
			<Button variant="ghost" size="md" onclick={() => (editOpen = false)} disabled={editSubmitting}>
				{m.gen_ui_cancel()}
			</Button>
			<Button variant="primary" size="md" disabled={editSubmitting || editLoading} onclick={() => {
				const form = document.getElementById('gu-edit-form') as HTMLFormElement | null;
				form?.requestSubmit();
			}}>
				{editSubmitting ? m.gen_ui_saving() : m.gen_ui_save()}
			</Button>
		{/snippet}
	</Dialog>

	<Dialog
		open={deleteTarget !== null}
		title={m.gen_ui_delete_title()}
		size="sm"
		onclose={() => (deleteTarget = null)}
	>
		{#if deleteTarget}
			<p class="gu-delete-copy">{m.gen_ui_delete_confirm({ name: deleteTarget.name })}</p>
		{/if}
		{#snippet footer()}
			<Button variant="ghost" size="md" onclick={() => (deleteTarget = null)} disabled={busyDelete !== null}>
				{m.gen_ui_cancel()}
			</Button>
			<Button variant="danger" size="md" onclick={confirmDelete} disabled={busyDelete !== null}>
				{m.gen_ui_remove()}
			</Button>
		{/snippet}
	</Dialog>
</div>

<style>
	.gu-root {
		display: flex;
		flex-direction: column;
		height: 100%;
		min-height: 0;
		background: transparent;
	}

	.gu-scroll {
		flex: 1;
		min-height: 0;
		overflow-y: auto;
	}

	.gu-page {
		display: flex;
		flex-direction: column;
		gap: 24px;
		max-width: 820px;
		margin: 0 auto;
		padding: 28px 24px 48px;
	}

	.gu-header {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: 16px;
		flex-wrap: wrap;
	}

	.gu-heading {
		display: flex;
		flex-direction: column;
		gap: 6px;
		min-width: 0;
		flex: 1 1 280px;
	}

	.gu-title {
		margin: 0;
		font-size: 20px;
		font-weight: 600;
		letter-spacing: -0.015em;
		color: var(--nv-text);
	}

	.gu-subtitle {
		margin: 0;
		font-size: 13.5px;
		line-height: 1.5;
		color: var(--nv-text-2);
		max-width: 62ch;
	}

	.gu-header-actions {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-shrink: 0;
	}

	.gu-section {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.gu-section-head {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 12px;
	}

	.gu-section-title {
		margin: 0;
		font-size: 12px;
		font-weight: 600;
		letter-spacing: 0.04em;
		text-transform: uppercase;
		color: var(--nv-text-3);
	}

	.gu-count {
		font-size: 12px;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.gu-list {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.gu-row {
		display: flex;
		align-items: flex-start;
		gap: 12px;
	}

	.gu-source {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.gu-source-top {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: 12px;
		flex-wrap: wrap;
	}

	.gu-radio-btn {
		display: flex;
		align-items: flex-start;
		gap: 12px;
		flex: 1 1 240px;
		min-width: 0;
		padding: 0;
		border: 0;
		background: transparent;
		text-align: left;
		color: inherit;
		cursor: pointer;
	}

	.gu-radio-btn:disabled {
		opacity: 0.6;
		cursor: wait;
	}

	.gu-radio-dot {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 20px;
		height: 20px;
		margin-top: 1px;
		border-radius: var(--nv-r-pill);
		border: 1.5px solid var(--nv-border-strong);
		background: var(--nv-bg);
		color: var(--nv-accent-ink);
		flex-shrink: 0;
		transition: border-color var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease;
	}

	.gu-radio-dot[data-checked='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent);
	}

	.gu-row-copy {
		display: flex;
		flex-direction: column;
		gap: 4px;
		min-width: 0;
	}

	.gu-row-top {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-wrap: wrap;
	}

	.gu-row-name {
		font-size: 14px;
		font-weight: 600;
		color: var(--nv-text);
		word-break: break-word;
	}

	.gu-row-desc {
		font-size: 13px;
		line-height: 1.45;
		color: var(--nv-text-2);
	}

	.gu-meta {
		display: flex;
		align-items: center;
		gap: 6px;
		flex-wrap: wrap;
		font-size: 12px;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.gu-source-actions {
		display: flex;
		align-items: center;
		gap: 6px;
		flex-shrink: 0;
	}

	.gu-url {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		max-width: 100%;
		padding-left: 32px;
		font-size: 12.5px;
		color: var(--nv-text-2);
		text-decoration: none;
	}

	.gu-url:hover {
		color: var(--nv-accent-text);
		text-decoration: underline;
	}

	.gu-url-text {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.gu-preview {
		margin: 0 0 0 32px;
		padding: 10px 12px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-2);
		font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
		font-size: 12px;
		line-height: 1.5;
		white-space: pre-wrap;
		word-break: break-word;
		max-height: 112px;
		overflow: hidden;
	}

	.gu-tips-grid {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 16px;
	}

	.gu-tip {
		display: flex;
		align-items: flex-start;
		gap: 10px;
	}

	.gu-tip-icon {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		border-radius: var(--nv-r-sm);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		flex-shrink: 0;
	}

	.gu-tip-title {
		margin: 0 0 2px;
		font-size: 13px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.gu-tip-desc {
		margin: 0;
		font-size: 12.5px;
		line-height: 1.45;
		color: var(--nv-text-2);
	}

	.gu-form {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	.gu-form-field {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.gu-form-label {
		font-size: 12px;
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.gu-hint {
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.gu-edit-badges {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.gu-cached-full {
		margin: 0;
		padding: 10px 12px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-2);
		font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
		font-size: 12px;
		line-height: 1.5;
		white-space: pre-wrap;
		word-break: break-word;
		max-height: 240px;
		overflow-y: auto;
	}

	.gu-delete-copy {
		margin: 0;
		font-size: 13.5px;
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	@media (max-width: 767px) {
		.gu-page {
			padding: 16px 16px 40px;
			gap: 20px;
		}

		.gu-tips-grid {
			grid-template-columns: 1fr;
		}

		.gu-url,
		.gu-preview {
			margin-left: 0;
			padding-left: 0;
		}

		.gu-source-actions {
			width: 100%;
			justify-content: flex-end;
		}
	}
</style>
