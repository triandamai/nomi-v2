<script lang="ts">
	import { untrack } from 'svelte';
	import { Check, History, RotateCcw, Shield, Trash2 } from '@lucide/svelte';
	import { goto, invalidate } from '$app/navigation';
	import type { CrewId } from '$lib/ds/agents/crew';
	import type { AgentShapeName, AgentTone } from '$lib/agentShapes';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { toasts } from '$lib/toasts';
	import { forgetAgentDmKey, forgetAgentDmSession } from '$lib/chat/dmThreads';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Switch from '$lib/ui/primitives/Switch.svelte';

	export type ManagedAgent = {
		agentType: string;
		name: string;
		role: string;
		look: CrewId;
		shape?: AgentShapeName;
		tone?: AgentTone;
	};

	type PermissionLevel = 'allow' | 'ask' | 'never';
	type PermissionRow = {
		key: string;
		label: string;
		description: string;
		level: PermissionLevel;
		default_level: PermissionLevel;
	};
	type SoulVersionRow = {
		version: number;
		text: string;
		created_at: string;
		is_current: boolean;
	};

	type Props = {
		open: boolean;
		agent: ManagedAgent | null;
		sessionId?: string | null;
		initialConfirmDelete?: boolean;
		onclose: () => void;
	};

	let {
		open = $bindable(false),
		agent,
		sessionId = null,
		initialConfirmDelete = false,
		onclose,
	}: Props = $props();

	const TAB_OPTIONS = [
		{ value: 'instructions', label: 'Instructions' },
		{ value: 'permissions', label: 'Permissions' },
		{ value: 'history', label: 'History' },
	];

	const LEVEL_OPTIONS = [
		{ value: 'allow', label: 'Allow' },
		{ value: 'ask', label: 'Ask' },
		{ value: 'never', label: 'Never' },
	];

	let tab = $state('instructions');
	let soul = $state('');
	let initialSoul = $state('');
	let soulVersion = $state(0);
	let enabled = $state(true);
	let permissions = $state<PermissionRow[]>([]);
	let versions = $state<SoulVersionRow[]>([]);
	let loading = $state(false);
	let saving = $state(false);
	let togglingEnabled = $state(false);
	let savingPermKey = $state<string | null>(null);
	let restoringVersion = $state<number | null>(null);
	let confirmingDelete = $state(false);
	let deleting = $state(false);
	let errorText = $state<string | null>(null);
	const openAgentType = $derived(open ? (agent?.agentType ?? '') : '');

	async function loadAgentDetails(agentType: string) {
		const res = await fetch(`/crew/${encodeURIComponent(agentType)}`).catch(() => null);
		if (!res || !res.ok) return null;
		return (await res.json().catch(() => null)) as {
			text?: string;
			version?: number;
			enabled?: boolean;
			permissions?: PermissionRow[];
			versions?: SoulVersionRow[];
		} | null;
	}

	$effect(() => {
		const agentType = openAgentType;
		if (!agentType) {
			confirmingDelete = false;
			errorText = null;
			return;
		}
		let cancelled = false;
		tab = 'instructions';
		loading = true;
		errorText = null;
		confirmingDelete = untrack(() => initialConfirmDelete);
		void loadAgentDetails(agentType)
			.then((data) => {
				if (cancelled) return;
				soul = data?.text ?? '';
				initialSoul = soul;
				soulVersion = data?.version ?? 0;
				enabled = data?.enabled ?? true;
				permissions = Array.isArray(data?.permissions) ? data.permissions : [];
				versions = Array.isArray(data?.versions) ? data.versions : [];
			})
			.catch(() => {
				if (cancelled) return;
				soul = '';
				initialSoul = '';
				soulVersion = 0;
				enabled = true;
				permissions = [];
				versions = [];
			})
			.finally(() => {
				if (!cancelled) loading = false;
			});
		return () => {
			cancelled = true;
		};
	});

	const dirty = $derived(soul !== initialSoul);

	function formatVersionDate(iso: string): string {
		const parsed = Date.parse(iso);
		if (Number.isNaN(parsed)) return '';
		return new Intl.DateTimeFormat(undefined, {
			day: 'numeric',
			month: 'short',
			hour: '2-digit',
			minute: '2-digit',
		}).format(parsed);
	}

	async function toggleActive(next: boolean) {
		if (!agent || togglingEnabled) return;
		const before = enabled;
		enabled = next;
		togglingEnabled = true;
		errorText = null;
		const res = await fetch(`/crew/${encodeURIComponent(agent.agentType)}`, {
			method: 'PATCH',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ enabled: next }),
		}).catch(() => null);
		togglingEnabled = false;
		if (!res || !res.ok) {
			enabled = before;
			const payload = (await res?.json().catch(() => null)) as { error?: string } | null;
			errorText = payload?.error ?? "Couldn't update crew status right now. Please try again.";
			return;
		}
		toasts.show({ kind: 'info', title: next ? `${agent.name} is active` : `${agent.name} is paused` });
		void invalidate('app:shell');
	}

	async function updatePermission(row: PermissionRow, nextLevel: string) {
		if (!agent || savingPermKey) return;
		if (nextLevel !== 'allow' && nextLevel !== 'ask' && nextLevel !== 'never') return;
		if (nextLevel === row.level) return;
		const before = permissions;
		permissions = permissions.map((item) =>
			item.key === row.key ? { ...item, level: nextLevel } : item,
		);
		savingPermKey = row.key;
		errorText = null;
		const res = await fetch(`/crew/${encodeURIComponent(agent.agentType)}`, {
			method: 'PATCH',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ permissions: [{ key: row.key, level: nextLevel }] }),
		}).catch(() => null);
		savingPermKey = null;
		if (!res || !res.ok) {
			permissions = before;
			const payload = (await res?.json().catch(() => null)) as { error?: string } | null;
			errorText = payload?.error ?? "Couldn't save permission right now. Please try again.";
			return;
		}
		const payload = (await res.json().catch(() => null)) as { permissions?: PermissionRow[] } | null;
		if (Array.isArray(payload?.permissions)) permissions = payload.permissions;
		toasts.show({ kind: 'success', title: `Updated ${row.label}` });
	}

	async function restoreVersion(version: number) {
		if (!agent || restoringVersion !== null) return;
		restoringVersion = version;
		errorText = null;
		const res = await fetch(`/crew/${encodeURIComponent(agent.agentType)}`, {
			method: 'PATCH',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ rollbackVersion: version }),
		}).catch(() => null);
		restoringVersion = null;
		if (!res || !res.ok) {
			const payload = (await res?.json().catch(() => null)) as { error?: string } | null;
			errorText = payload?.error ?? "Couldn't restore that version right now. Please try again.";
			return;
		}
		const fresh = await loadAgentDetails(agent.agentType);
		if (fresh) {
			soul = fresh.text ?? '';
			initialSoul = soul;
			soulVersion = fresh.version ?? 0;
			versions = Array.isArray(fresh.versions) ? fresh.versions : versions;
		}
		tab = 'instructions';
		toasts.show({ kind: 'success', title: `Restored v${version} for ${agent.name}` });
	}

	async function saveSoul() {
		if (!agent || saving || loading) return;
		saving = true;
		errorText = null;
		const res = await fetch(`/crew/${encodeURIComponent(agent.agentType)}`, {
			method: 'PUT',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ text: soul.trim() }),
		}).catch(() => null);
		saving = false;
		if (!res) {
			errorText = "Couldn't reach Nomi right now. Check your connection and try again.";
			return;
		}
		const payload = (await res.json().catch(() => null)) as { text?: string; version?: number; error?: string } | null;
		if (!res.ok) {
			errorText = payload?.error ?? "Couldn't save instructions right now. Please try again.";
			return;
		}
		initialSoul = payload?.text ?? soul.trim();
		soul = initialSoul;
		if (typeof payload?.version === 'number') soulVersion = payload.version;
		toasts.show({ kind: 'success', title: `Updated ${agent.name}` });
		open = false;
		onclose();
	}

	async function removeAgent() {
		if (!agent || deleting) return;
		deleting = true;
		errorText = null;
		const removedName = agent.name;
		const res = await fetch(`/crew/${encodeURIComponent(agent.agentType)}`, {
			method: 'DELETE',
		}).catch(() => null);
		deleting = false;
		if (!res) {
			errorText = "Couldn't reach Nomi right now. Check your connection and try again.";
			return;
		}
		if (!res.ok) {
			const payload = (await res.json().catch(() => null)) as { error?: string } | null;
			errorText = payload?.error ?? "Couldn't remove this crew right now. Please try again.";
			return;
		}
		forgetAgentDmKey(removedName);
		if (sessionId) forgetAgentDmSession(sessionId);
		open = false;
		confirmingDelete = false;
		onclose();
		await invalidate('app:shell');
		toasts.show({ kind: 'success', title: `${removedName} removed from your crew` });
		void goto('/chats');
	}
</script>

{#if agent}
	<Dialog bind:open title={agent.name} size="md" {onclose}>
		<div class="cad-root">
			<div class="cad-head">
				<Mascot agent={agent.look} shape={agent.shape} tone={agent.tone} size={32} live />
				<div class="cad-head-copy">
					<div class="cad-head-top">
						<span class="cad-name">{agent.name}</span>
						<Badge tone={enabled ? 'accent' : 'warn'}>{enabled ? 'Active' : 'Paused'}</Badge>
					</div>
					{#if agent.role.trim().toLowerCase() !== agent.name.trim().toLowerCase()}
						<span class="cad-role">{agent.role}</span>
					{/if}
				</div>
				<div class="cad-head-toggle">
					<Switch
						checked={enabled}
						label={enabled ? `Pause ${agent.name}` : `Resume ${agent.name}`}
						disabled={loading || togglingEnabled || deleting}
						onchange={(next) => void toggleActive(next)}
					/>
				</div>
			</div>

			<Segmented
				options={TAB_OPTIONS}
				bind:value={tab}
				ariaLabel="Crew settings sections"
				size="md"
			/>

			{#if tab === 'instructions'}
				<label class="cad-field">
					<span class="cad-label-row">
						<span class="cad-label">Instructions & style</span>
						{#if soulVersion > 0}
							<span class="cad-ver">v{soulVersion}</span>
						{/if}
					</span>
					<textarea
						bind:value={soul}
						rows="5"
						disabled={loading || saving || deleting}
						placeholder={loading ? 'Loading instructions…' : 'Describe how this crew should think, write, and check with you…'}
						class="cad-textarea outline-none"
					></textarea>
				</label>
			{:else if tab === 'permissions'}
				{#if loading}
					<p class="cad-empty-note">Loading permissions…</p>
				{:else if permissions.length === 0}
					<div class="cad-empty-box">
						<Icon icon={Shield} size={18} />
						<p class="cad-empty-title">No external tool permissions</p>
						<p class="cad-empty-sub">This crew only replies in chat and doesn't call external tools yet.</p>
					</div>
				{:else}
					<div class="cad-perm-list">
						{#each permissions as row (row.key)}
							<div class="cad-perm-row">
								<div class="cad-perm-copy">
									<span class="cad-perm-label">{row.label}</span>
									{#if row.description}
										<span class="cad-perm-desc">{row.description}</span>
									{/if}
								</div>
								<div class="cad-perm-ctrl">
									<Segmented
										options={LEVEL_OPTIONS}
										value={row.level}
										ariaLabel={`${row.label} permission`}
										size="sm"
										onchange={(next) => void updatePermission(row, next)}
									/>
								</div>
							</div>
						{/each}
					</div>
				{/if}
			{:else}
				{#if loading}
					<p class="cad-empty-note">Loading version history…</p>
				{:else if versions.length === 0}
					<div class="cad-empty-box">
						<Icon icon={History} size={18} />
						<p class="cad-empty-title">No saved versions yet</p>
						<p class="cad-empty-sub">Every time you save instructions, Nomi keeps a snapshot you can restore later.</p>
					</div>
				{:else}
					<div class="cad-hist-list">
						{#each versions as item (item.version)}
							<div class="cad-hist-row">
								<div class="cad-hist-top">
									<span class="cad-hist-ver">v{item.version}</span>
									{#if item.is_current}
										<Badge tone="accent">Current</Badge>
									{/if}
									{#if item.created_at}
										<span class="cad-hist-time">{formatVersionDate(item.created_at)}</span>
									{/if}
									{#if !item.is_current}
										<Button
											variant="secondary"
											size="sm"
											loading={restoringVersion === item.version}
											disabled={restoringVersion !== null}
											onclick={() => void restoreVersion(item.version)}
										>
											<Icon icon={RotateCcw} size={12} />
											<span>Restore</span>
										</Button>
									{/if}
								</div>
								<p class="cad-hist-text">{item.text || 'Empty instructions'}</p>
							</div>
						{/each}
					</div>
				{/if}
			{/if}

			{#if errorText}
				<p class="cad-error" role="alert">{errorText}</p>
			{/if}

			{#if confirmingDelete}
				<div class="cad-confirm">
					<p class="cad-confirm-copy">
						Remove <strong>{agent.name}</strong> from your crew? Past chats stay in your history.
					</p>
					<div class="cad-confirm-actions">
						<Button variant="secondary" size="sm" disabled={deleting} onclick={() => (confirmingDelete = false)}>
							<span>Keep crew</span>
						</Button>
						<Button variant="danger" size="sm" disabled={deleting} onclick={() => void removeAgent()}>
							<Icon icon={Trash2} size={14} />
							<span>{deleting ? 'Removing…' : 'Confirm remove'}</span>
						</Button>
					</div>
				</div>
			{/if}
		</div>

		{#snippet footer()}
			<div class="cad-foot" data-mode={tab === 'instructions' && !confirmingDelete ? 'edit' : confirmingDelete ? 'confirm' : 'view'}>
				{#if !confirmingDelete}
					<div class="cad-foot-left">
						<Button variant="ghost" size="md" width="full" disabled={saving || deleting} onclick={() => (confirmingDelete = true)}>
							<Icon icon={Trash2} size={14} />
							<span>Remove crew</span>
						</Button>
					</div>
				{/if}
				<div class="cad-foot-cancel">
					<Button variant="secondary" width="full" disabled={saving || deleting} onclick={() => (open = false)}>
						<span>{tab === 'instructions' ? 'Cancel' : 'Done'}</span>
					</Button>
				</div>
				{#if tab === 'instructions'}
					<div class="cad-foot-save">
						<Button variant="primary" width="full" disabled={loading || saving || deleting || !dirty} onclick={() => void saveSoul()}>
							<Icon icon={Check} size={14} />
							<span>{saving ? 'Saving…' : 'Save changes'}</span>
						</Button>
					</div>
				{/if}
			</div>
		{/snippet}
	</Dialog>
{/if}

<style>
	.cad-root {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	.cad-head {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 12px 14px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
	}

	.cad-head-copy {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 3px;
		min-width: 0;
	}

	.cad-head-top {
		display: flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}

	.cad-head-toggle {
		flex-shrink: 0;
	}

	.cad-name {
		font-size: 14.5px;
		font-weight: 600;
		color: var(--nv-text);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.cad-role {
		font-size: 12.5px;
		line-height: 1.4;
		color: var(--nv-text-3);
	}

	.cad-field {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.cad-label-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.cad-label {
		font-size: 12.5px;
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.cad-ver {
		font-family: var(--nv-font-mono);
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.cad-textarea {
		width: 100%;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		padding: 11px 13px;
		font-size: 14px;
		line-height: 1.5;
		color: var(--nv-text);
		font-family: inherit;
		resize: vertical;
		transition: border-color var(--nv-dur-fast) ease;
	}

	.cad-textarea:focus {
		border-color: var(--nv-accent);
	}

	.cad-textarea::placeholder {
		color: var(--nv-text-3);
	}

	.cad-empty-note {
		margin: 0;
		padding: 20px 0;
		text-align: center;
		font-size: 13px;
		color: var(--nv-text-3);
	}

	.cad-empty-box {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 6px;
		padding: 24px 16px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		text-align: center;
		color: var(--nv-text-3);
	}

	.cad-empty-title {
		margin: 0;
		font-size: 13.5px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.cad-empty-sub {
		margin: 0;
		max-width: 300px;
		font-size: 12.5px;
		line-height: 1.45;
		color: var(--nv-text-3);
	}

	.cad-perm-list,
	.cad-hist-list {
		display: flex;
		flex-direction: column;
		gap: 8px;
		max-height: 280px;
		overflow-y: auto;
	}

	.cad-perm-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 10px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.cad-perm-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.cad-perm-label {
		font-size: 13px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.cad-perm-desc {
		font-size: 12px;
		line-height: 1.4;
		color: var(--nv-text-3);
	}

	.cad-perm-ctrl {
		flex-shrink: 0;
	}

	.cad-hist-row {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 10px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.cad-hist-top {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.cad-hist-ver {
		font-family: var(--nv-font-mono);
		font-size: 12px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.cad-hist-time {
		margin-inline-end: auto;
		font-size: 11.5px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.cad-hist-text {
		margin: 0;
		font-size: 12.5px;
		line-height: 1.45;
		color: var(--nv-text-2);
		display: -webkit-box;
		-webkit-line-clamp: 3;
		line-clamp: 3;
		-webkit-box-orient: vertical;
		overflow: hidden;
		white-space: pre-wrap;
	}

	.cad-error {
		margin: 0;
		padding: 9px 12px;
		border-radius: var(--nv-r-sm);
		background: var(--nv-danger-soft);
		color: var(--nv-danger);
		font-size: 13px;
		line-height: 1.4;
	}

	.cad-confirm {
		display: flex;
		flex-direction: column;
		gap: 10px;
		padding: 12px 14px;
		border-radius: var(--nv-r-md);
		border: 1px solid color-mix(in oklab, var(--nv-danger) 30%, var(--nv-border));
		background: var(--nv-danger-soft);
	}

	.cad-confirm-copy {
		margin: 0;
		font-size: 13px;
		line-height: 1.45;
		color: var(--nv-text);
	}

	.cad-confirm-actions {
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
	}

	.cad-foot {
		display: flex;
		width: 100%;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
	}

	.cad-foot-left {
		margin-inline-end: auto;
	}

	.cad-foot-left,
	.cad-foot-cancel,
	.cad-foot-save {
		flex-shrink: 0;
	}

	@container (max-width: 440px) {
		.cad-foot {
			display: grid;
			grid-template-columns: 1fr 1fr;
			gap: 8px;
		}

		.cad-foot-left {
			margin-inline-end: 0;
		}

		.cad-foot[data-mode='edit'] .cad-foot-save {
			grid-column: 1 / -1;
			order: -1;
		}

		.cad-foot[data-mode='confirm'] .cad-foot-cancel:only-child {
			grid-column: 1 / -1;
		}

		.cad-textarea {
			font-size: 16px;
		}

		.cad-perm-row {
			flex-direction: column;
			align-items: stretch;
		}

		.cad-confirm-actions {
			display: grid;
			grid-template-columns: 1fr 1fr;
		}
	}
</style>
