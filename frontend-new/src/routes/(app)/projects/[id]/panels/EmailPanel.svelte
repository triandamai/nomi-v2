<script lang="ts">
	import {
		Ban,
		CheckCircle2,
		Clock,
		Download,
		Globe,
		LineChart,
		Mail,
		Plus,
		RefreshCw,
		Send,
		Trash2,
		Upload,
	} from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type { ProjectEmailOverview } from '$lib/adapters/api';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import Textarea from '$lib/ui/primitives/Textarea.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';

	export type EmailTab = 'verify' | 'send' | 'receive' | 'history' | 'suppressions' | 'reputation';

	export type EmailPanelProps = {
		projectId?: string;
		overview: ProjectEmailOverview | null;
		loading?: boolean;
		failed?: boolean;
		busy?: boolean;
		canEdit?: boolean;
		onRetry?: () => void;
		onRefresh?: () => void;
		onAddIdentity?: (kind: 'address' | 'domain', value: string) => Promise<boolean> | boolean;
		onVerifyIdentity?: (id: string) => void;
		onRemoveIdentity?: (id: string) => void;
		onSendEmail?: (input: { from_address: string; to_address: string; subject: string; body: string }) => Promise<boolean> | boolean;
		onAddSuppression?: (email: string, reason: string) => Promise<boolean> | boolean;
		onRemoveSuppression?: (id: string) => void;
		onImportSuppressions?: (csv: string) => Promise<boolean> | boolean;
		class?: string;
	};

	let {
		projectId = '',
		overview,
		loading = false,
		failed = false,
		busy = false,
		canEdit = true,
		onRetry,
		onRefresh,
		onAddIdentity,
		onVerifyIdentity,
		onRemoveIdentity,
		onSendEmail,
		onAddSuppression,
		onRemoveSuppression,
		onImportSuppressions,
		class: className = '',
	}: EmailPanelProps = $props();

	let activeTab = $state<EmailTab>('verify');
	let addModalKind = $state<'address' | 'domain' | null>(null);
	let identityValue = $state('');
	let suppressionModalOpen = $state(false);
	let suppressionEmail = $state('');
	let suppressionReason = $state('manual');
	let suppressionFilter = $state('');
	let csvInput = $state<HTMLInputElement>();

	let sendFrom = $state('');
	let sendTo = $state('');
	let sendSubject = $state('');
	let sendBody = $state('');

	const addresses = $derived((overview?.identities ?? []).filter((i) => i.kind === 'address'));
	const domains = $derived((overview?.identities ?? []).filter((i) => i.kind === 'domain'));
	const verifiedIdentities = $derived((overview?.identities ?? []).filter((i) => i.status === 'verified'));

	const senderOptions = $derived.by(() =>
		verifiedIdentities.map((id) => ({
			value: id.kind === 'address' ? id.value : `hello@${id.value}`,
			label: id.kind === 'address' ? id.value : `hello@${id.value}`,
		})),
	);

	$effect(() => {
		if (!sendFrom && senderOptions.length > 0) {
			sendFrom = senderOptions[0].value;
		}
	});

	const filteredSuppressions = $derived.by(() => {
		const list = overview?.suppressions ?? [];
		const q = suppressionFilter.trim().toLowerCase();
		if (!q) return list;
		return list.filter((s) => s.email.toLowerCase().includes(q) || s.reason.toLowerCase().includes(q));
	});

	const submitIdentity = async () => {
		if (!addModalKind || !identityValue.trim()) return;
		const ok = await onAddIdentity?.(addModalKind, identityValue.trim());
		if (ok) {
			identityValue = '';
			addModalKind = null;
		}
	};

	const submitSend = async () => {
		if (!sendFrom.trim() || !sendTo.trim() || !sendSubject.trim() || !sendBody.trim()) return;
		const ok = await onSendEmail?.({
			from_address: sendFrom.trim(),
			to_address: sendTo.trim(),
			subject: sendSubject.trim(),
			body: sendBody.trim(),
		});
		if (ok) {
			sendTo = '';
			sendSubject = '';
			sendBody = '';
		}
	};

	const submitSuppression = async () => {
		if (!suppressionEmail.trim()) return;
		const ok = await onAddSuppression?.(suppressionEmail.trim(), suppressionReason);
		if (ok) {
			suppressionEmail = '';
			suppressionReason = 'manual';
			suppressionModalOpen = false;
		}
	};

	const handleCsvFile = async (event: Event) => {
		const input = event.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		input.value = '';
		if (!file) return;
		const text = await file.text();
		await onImportSuppressions?.(text);
	};

	const formatDate = (iso: string): string => {
		const ts = Date.parse(iso);
		if (Number.isNaN(ts)) return iso;
		return new Date(ts).toLocaleDateString(undefined, { month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit' });
	};
</script>

<div class="em-root {className}">
	<input bind:this={csvInput} type="file" accept=".csv,text/csv" class="em-hidden" onchange={handleCsvFile} />

	<div class="em-tabs" role="tablist" aria-label={m.email_title()}>
		{#each [
			{ id: 'verify', label: m.email_tab_verify() },
			{ id: 'send', label: m.email_tab_send() },
			{ id: 'receive', label: m.email_tab_receive() },
			{ id: 'history', label: m.email_tab_history() },
			{ id: 'suppressions', label: m.email_tab_suppressions() },
			{ id: 'reputation', label: m.email_tab_reputation() },
		] as tab (tab.id)}
			<button
				type="button"
				role="tab"
				class="em-tab"
				class:active={activeTab === tab.id}
				aria-selected={activeTab === tab.id}
				onclick={() => (activeTab = tab.id as EmailTab)}
			>
				{tab.label}
			</button>
		{/each}
	</div>

	{#if loading && !overview}
		<div class="em-skeleton">
			<Skeleton shape="card" height="140px" />
			<Skeleton shape="card" height="140px" />
		</div>
	{:else if failed && !overview}
		<StateBanner
			kind="error"
			title={m.email_load_failed()}
			detail={m.branding_load_failed_body()}
			actionLabel={m.action_retry()}
			onAction={onRetry}
		/>
	{:else if activeTab === 'verify'}
		<section class="em-section">
			<div class="em-section-head">
				<h3 class="em-section-title">{m.email_addresses_heading()}</h3>
				{#if addresses.length > 0 && canEdit}
					<Button variant="secondary" size="sm" onclick={() => (addModalKind = 'address')}>
						<Icon icon={Plus} size={14} />
						{m.email_add_address()}
					</Button>
				{/if}
			</div>
			{#if addresses.length === 0}
				<div class="em-empty-card">
					<Icon icon={Mail} size={20} />
					<p class="em-empty-title">{m.email_addresses_empty()}</p>
					{#if canEdit}
						<Button variant="primary" size="sm" onclick={() => (addModalKind = 'address')}>
							<Icon icon={Plus} size={14} />
							{m.email_add_address()}
						</Button>
					{/if}
				</div>
			{:else}
				<div class="em-card-list">
					{#each addresses as item (item.id)}
						<div class="em-identity-row">
							<div class="em-identity-main">
								<span class="em-identity-value">{item.value}</span>
								<Badge tone={item.status === 'verified' ? 'accent' : 'warn'}>
									{item.status === 'verified' ? m.email_status_verified() : m.email_status_pending()}
								</Badge>
							</div>
							{#if canEdit}
								<div class="em-row-actions">
									{#if item.status !== 'verified'}
										<Button variant="secondary" size="sm" onclick={() => onVerifyIdentity?.(item.id)}>
											<Icon icon={CheckCircle2} size={14} />
											{m.email_verify_now()}
										</Button>
									{/if}
									<Button
										variant="ghost"
										size="sm"
										iconOnly
										ariaLabel={m.email_remove()}
										onclick={() => onRemoveIdentity?.(item.id)}
									>
										<Icon icon={Trash2} size={14} />
									</Button>
								</div>
							{/if}
						</div>
					{/each}
				</div>
			{/if}
		</section>

		<section class="em-section">
			<div class="em-section-head">
				<h3 class="em-section-title">{m.email_domains_heading()}</h3>
				{#if domains.length > 0 && canEdit}
					<Button variant="secondary" size="sm" onclick={() => (addModalKind = 'domain')}>
						<Icon icon={Plus} size={14} />
						{m.email_add_domain()}
					</Button>
				{/if}
			</div>
			{#if domains.length === 0}
				<div class="em-empty-card">
					<Icon icon={Globe} size={20} />
					<p class="em-empty-title">{m.email_domains_empty()}</p>
					{#if canEdit}
						<Button variant="primary" size="sm" onclick={() => (addModalKind = 'domain')}>
							<Icon icon={Plus} size={14} />
							{m.email_add_domain()}
						</Button>
					{/if}
				</div>
			{:else}
				<div class="em-card-list">
					{#each domains as item (item.id)}
						<div class="em-domain-block">
							<div class="em-identity-row">
								<div class="em-identity-main">
									<span class="em-identity-value">{item.value}</span>
									<Badge tone={item.status === 'verified' ? 'accent' : 'warn'}>
										{item.status === 'verified' ? m.email_status_verified() : m.email_status_pending()}
									</Badge>
								</div>
								{#if canEdit}
									<div class="em-row-actions">
										{#if item.status !== 'verified'}
											<Button variant="secondary" size="sm" onclick={() => onVerifyIdentity?.(item.id)}>
												<Icon icon={CheckCircle2} size={14} />
												{m.email_verify_now()}
											</Button>
										{/if}
										<Button
											variant="ghost"
											size="sm"
											iconOnly
											ariaLabel={m.email_remove()}
											onclick={() => onRemoveIdentity?.(item.id)}
										>
											<Icon icon={Trash2} size={14} />
										</Button>
									</div>
								{/if}
							</div>
							{#if item.dns_records.length > 0 && item.status !== 'verified'}
								<div class="em-dns-list" data-nv-scroll>
									{#each item.dns_records as rec (rec.host + rec.value)}
										<div class="em-dns-row">
											<span class="em-dns-type">{rec.record_type}</span>
											<code class="em-dns-code">{rec.host}</code>
											<code class="em-dns-code">{rec.value}</code>
										</div>
									{/each}
								</div>
							{/if}
						</div>
					{/each}
				</div>
			{/if}
		</section>
	{:else if activeTab === 'send'}
		{#if verifiedIdentities.length === 0}
			<div class="em-gate-banner">
				<span class="em-gate-text">{m.email_send_gate()}</span>
				<Button variant="secondary" size="sm" onclick={() => (activeTab = 'verify')}>
					{m.email_tab_verify()}
				</Button>
			</div>
		{:else}
			<div class="em-form-card">
				<Select label={m.email_from_label()} bind:value={sendFrom} options={senderOptions} />
				<Input label={m.email_to_label()} type="email" placeholder="customer@example.com" bind:value={sendTo} />
				<Input label={m.email_subject_label()} placeholder="Order confirmation" bind:value={sendSubject} />
				<Textarea label={m.email_body_label()} rows={4} placeholder="Write a test message…" bind:value={sendBody} />
				<div class="em-form-footer">
					<Button variant="primary" size="sm" loading={busy} onclick={submitSend}>
						<Icon icon={Send} size={14} />
						{busy ? m.email_sending() : m.email_send_cta()}
					</Button>
				</div>
			</div>
		{/if}
	{:else if activeTab === 'receive'}
		<div class="em-empty-card">
			<Icon icon={Clock} size={20} />
			<p class="em-empty-title">{m.email_receive_heading()}</p>
			<p class="em-empty-body">{m.email_receive_body()}</p>
			<span class="em-coming-soon">{m.email_coming_soon()}</span>
			<Button variant="secondary" size="sm" onclick={() => (activeTab = 'verify')}>
				{m.email_verify_domain_cta()}
			</Button>
		</div>
	{:else if activeTab === 'history'}
		{#if !overview?.messages.length}
			<div class="em-empty-card">
				<Icon icon={Mail} size={20} />
				<p class="em-empty-title">{m.email_history_empty()}</p>
				<p class="em-empty-body">{m.email_history_empty_body()}</p>
				<Button variant="secondary" size="sm" onclick={onRefresh}>
					<Icon icon={RefreshCw} size={14} />
					{m.email_refresh()}
				</Button>
			</div>
		{:else}
			<div class="em-table-wrap" data-nv-scroll>
				<table class="em-table">
					<thead>
						<tr>
							<th>{m.email_col_to()}</th>
							<th>{m.email_col_subject()}</th>
							<th>{m.email_col_status()}</th>
							<th>{m.email_col_sent()}</th>
						</tr>
					</thead>
					<tbody>
						{#each overview.messages as msg (msg.id)}
							<tr>
								<td>{msg.to_address}</td>
								<td>{msg.subject}</td>
								<td>
									<Badge tone={msg.status === 'delivered' || msg.status === 'queued' ? 'accent' : 'danger'}>
										{msg.status}
									</Badge>
								</td>
								<td class="em-muted">{formatDate(msg.created_at)}</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		{/if}
	{:else if activeTab === 'suppressions'}
		<div class="em-info-banner">
			<Icon icon={Ban} size={16} />
			<div class="em-info-copy">
				<span class="em-info-title">{m.email_suppressions_banner_title()}</span>
				<span class="em-info-body">{m.email_suppressions_banner_body()}</span>
			</div>
		</div>

		<div class="em-toolbar">
			<div class="em-search">
				<Input
					type="search"
					placeholder={m.email_suppressions_filter()}
					bind:value={suppressionFilter}
				/>
			</div>
			<div class="em-toolbar-actions">
				{#if canEdit}
					<Button variant="secondary" size="sm" onclick={() => csvInput?.click()}>
						<Icon icon={Upload} size={14} />
						{m.email_import_csv()}
					</Button>
				{/if}
				{#if projectId}
					<Button
						variant="secondary"
						size="sm"
						href={`/projects/${encodeURIComponent(projectId)}/email/suppressions/export`}
					>
						<Icon icon={Download} size={14} />
						{m.email_export_csv()}
					</Button>
				{/if}
				{#if canEdit}
					<Button variant="primary" size="sm" onclick={() => (suppressionModalOpen = true)}>
						<Icon icon={Plus} size={14} />
						{m.email_add_suppression()}
					</Button>
				{/if}
			</div>
		</div>

		{#if filteredSuppressions.length === 0}
			<div class="em-empty-card">
				<p class="em-empty-title">{m.email_suppressions_empty()}</p>
			</div>
		{:else}
			<div class="em-table-wrap" data-nv-scroll>
				<table class="em-table">
					<thead>
						<tr>
							<th>{m.email_col_address()}</th>
							<th>{m.email_col_reason()}</th>
							<th>{m.email_col_suppressed()}</th>
							<th></th>
						</tr>
					</thead>
					<tbody>
						{#each filteredSuppressions as item (item.id)}
							<tr>
								<td>{item.email}</td>
								<td class="em-muted">{item.reason}</td>
								<td class="em-muted">{formatDate(item.created_at)}</td>
								<td class="em-col-right">
									{#if canEdit}
										<Button
											variant="ghost"
											size="sm"
											iconOnly
											ariaLabel={m.email_remove()}
											onclick={() => onRemoveSuppression?.(item.id)}
										>
											<Icon icon={Trash2} size={14} />
										</Button>
									{/if}
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		{/if}
	{:else if overview}
		{#if overview.reputation.sent === 0}
			<div class="em-empty-card">
				<Icon icon={LineChart} size={20} />
				<p class="em-empty-title">{m.email_reputation_empty()}</p>
				<p class="em-empty-body">{m.email_reputation_empty_body()}</p>
				<Button variant="secondary" size="sm" onclick={() => (activeTab = 'verify')}>
					{m.email_tab_verify()}
				</Button>
			</div>
		{:else}
			<div class="em-rep-grid">
				<div class="em-rep-card">
					<span class="em-rep-label">{m.email_metric_delivered()}</span>
					<span class="em-rep-value em-num">{overview.reputation.delivered}</span>
				</div>
				<div class="em-rep-card">
					<span class="em-rep-label">{m.email_metric_delivery_rate()}</span>
					<span class="em-rep-value em-num">{overview.reputation.delivery_rate.toFixed(1)}%</span>
				</div>
				<div class="em-rep-card">
					<span class="em-rep-label">{m.email_metric_bounce_rate()}</span>
					<span class="em-rep-value em-num">{overview.reputation.bounce_rate.toFixed(1)}%</span>
				</div>
				<div class="em-rep-card">
					<span class="em-rep-label">{m.email_metric_complaint_rate()}</span>
					<span class="em-rep-value em-num">{overview.reputation.complaint_rate.toFixed(1)}%</span>
				</div>
			</div>
		{/if}
	{/if}

	<Dialog
		open={addModalKind !== null}
		onclose={() => (addModalKind = null)}
		title={addModalKind === 'domain' ? m.email_add_domain() : m.email_add_address()}
		size="sm"
	>
		<div class="em-modal-body">
			<Input
				label={addModalKind === 'domain' ? m.email_domains_heading() : m.email_addresses_heading()}
				type={addModalKind === 'domain' ? 'text' : 'email'}
				placeholder={addModalKind === 'domain' ? 'kopikita.id' : 'hello@kopikita.id'}
				bind:value={identityValue}
			/>
		</div>
		{#snippet footer()}
			<Button variant="secondary" size="sm" onclick={() => (addModalKind = null)}>
				{m.action_cancel()}
			</Button>
			<Button variant="primary" size="sm" loading={busy} onclick={submitIdentity}>
				Add
			</Button>
		{/snippet}
	</Dialog>

	<Dialog bind:open={suppressionModalOpen} title={m.email_add_suppression()} size="sm">
		<div class="em-modal-body">
			<Input
				label={m.email_col_address()}
				type="email"
				placeholder="bounce@example.com"
				bind:value={suppressionEmail}
			/>
			<Select
				label={m.email_col_reason()}
				bind:value={suppressionReason}
				options={[
					{ value: 'manual', label: 'Manual' },
					{ value: 'hard_bounce', label: 'Hard bounce' },
					{ value: 'spam_complaint', label: 'Spam complaint' },
					{ value: 'unsubscribe', label: 'Unsubscribe' },
				]}
			/>
		</div>
		{#snippet footer()}
			<Button variant="secondary" size="sm" onclick={() => (suppressionModalOpen = false)}>
				{m.action_cancel()}
			</Button>
			<Button variant="primary" size="sm" onclick={submitSuppression}>
				Save
			</Button>
		{/snippet}
	</Dialog>
</div>

<style>
	.em-root {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		gap: 16px;
		color: var(--nv-text);
		font-family: var(--nv-font-sans);
	}

	.em-hidden {
		display: none;
	}

	.em-tabs {
		display: flex;
		align-items: center;
		gap: 20px;
		border-bottom: 1px solid var(--nv-border);
		overflow-x: auto;
	}

	.em-tab {
		background: transparent;
		border: none;
		border-bottom: 2px solid transparent;
		padding: 12px 0;
		margin-bottom: -1px;
		font-size: var(--nv-text-md);
		font-weight: 400;
		color: var(--nv-text-2);
		cursor: pointer;
		white-space: nowrap;
		transition: color 140ms var(--nv-ease-out), border-color 140ms var(--nv-ease-out);
	}

	.em-tab:hover {
		color: var(--nv-text);
	}

	.em-tab.active {
		color: var(--nv-text);
		font-weight: 500;
		border-bottom-color: var(--nv-text);
	}

	.em-skeleton {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.em-section {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.em-section-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	.em-section-title {
		margin: 0;
		font-size: var(--nv-text-md);
		font-weight: 500;
		color: var(--nv-text);
	}

	.em-empty-card {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		text-align: center;
		gap: 12px;
		padding: 32px 16px;
		background: var(--nv-surface);
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		color: var(--nv-text-2);
	}

	.em-empty-title {
		margin: 0;
		font-size: var(--nv-text-md);
		font-weight: 500;
		color: var(--nv-text);
	}

	.em-empty-body,
	.em-coming-soon {
		margin: 0;
		font-size: var(--nv-text-sm);
		color: var(--nv-text-2);
	}

	.em-card-list {
		background: var(--nv-surface);
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		overflow: hidden;
	}

	.em-identity-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 12px 16px;
	}

	.em-identity-row + .em-identity-row,
	.em-domain-block + .em-domain-block {
		border-top: 1px solid var(--nv-border);
	}

	.em-identity-main {
		display: flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
		flex-wrap: wrap;
	}

	.em-identity-value {
		font-size: var(--nv-text-md);
		font-weight: 500;
		color: var(--nv-text);
	}

	.em-row-actions {
		display: inline-flex;
		align-items: center;
		gap: 8px;
	}

	.em-dns-list {
		border-top: 1px solid var(--nv-border);
		padding: 12px 16px;
		background: var(--nv-surface-2);
		display: flex;
		flex-direction: column;
		gap: 8px;
		overflow-x: auto;
	}

	.em-dns-row {
		display: grid;
		grid-template-columns: 56px minmax(120px, 1fr) minmax(180px, 2fr);
		gap: 8px;
		align-items: center;
		font-size: var(--nv-text-sm);
	}

	.em-dns-type {
		color: var(--nv-text-2);
		font-weight: 500;
	}

	.em-dns-code {
		font-family: var(--nv-font-mono);
		font-size: var(--nv-text-sm);
		color: var(--nv-text);
		word-break: break-all;
	}

	.em-gate-banner {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 16px;
		background: var(--nv-surface);
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
	}

	.em-gate-text {
		font-size: var(--nv-text-md);
		color: var(--nv-text);
	}

	.em-form-card {
		background: var(--nv-surface);
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		padding: 16px;
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.em-form-footer {
		display: flex;
		justify-content: flex-end;
	}

	.em-info-banner {
		display: flex;
		align-items: flex-start;
		gap: 12px;
		padding: 16px;
		background: var(--nv-surface);
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		color: var(--nv-text);
	}

	.em-info-copy {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.em-info-title {
		font-size: var(--nv-text-md);
		font-weight: 500;
	}

	.em-info-body {
		font-size: var(--nv-text-sm);
		color: var(--nv-text-2);
	}

	.em-toolbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	.em-search {
		flex: 1 1 180px;
		min-width: 0;
	}

	.em-toolbar-actions {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-wrap: wrap;
	}

	.em-table-wrap {
		background: var(--nv-surface);
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		overflow-x: auto;
	}

	.em-table {
		width: 100%;
		border-collapse: collapse;
		font-size: var(--nv-text-md);
	}

	.em-table th,
	.em-table td {
		padding: 12px 16px;
		text-align: left;
		border-bottom: 1px solid var(--nv-border);
		white-space: nowrap;
	}

	.em-table th {
		font-size: var(--nv-text-sm);
		font-weight: 500;
		color: var(--nv-text-2);
		background: var(--nv-surface-2);
	}

	.em-col-right {
		text-align: right;
	}

	.em-muted {
		color: var(--nv-text-2);
	}

	.em-rep-grid {
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		gap: 12px;
	}

	.em-rep-card {
		background: var(--nv-surface);
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		padding: 16px;
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.em-rep-label {
		font-size: var(--nv-text-sm);
		color: var(--nv-text-2);
	}

	.em-rep-value {
		font-size: var(--nv-text-lg);
		font-weight: 500;
		color: var(--nv-text);
	}

	.em-num {
		font-variant-numeric: tabular-nums;
	}

	.em-modal-body {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 8px 0;
	}

	@container (max-width: 600px) {
		.em-toolbar,
		.em-gate-banner {
			flex-direction: column;
			align-items: stretch;
		}

		.em-search {
			flex: 0 0 auto;
		}

		.em-rep-grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}
</style>
