<script lang="ts">
	import { Check, Copy, Download, KeyRound, Pencil, Trash2, UserMinus, Users } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type { ProjectMembers } from '$lib/adapters/api';
	import type { TransferTarget } from '$lib/server/workspace';
	import { maskAddress } from '$lib/settings/connections';
	import type { InviteSent } from '../workspace.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Card from '$lib/ui/primitives/Card.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Switch from '$lib/ui/primitives/Switch.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import { sanitizeUiError } from './plainError';

	export type SettingsDialogKind = 'transfer' | 'takedown' | 'delete' | 'rename';

	export type TeamSettingsPanelProps = {
		mode: 'people' | 'settings';
		projectId: string;
		projectName: string;
		orgName: string;
		liveUrl?: string | null;
		shownUrl?: string | null;
		fileCount?: number;
		deployCount?: number;
		people?: ProjectMembers | null;
		secretsCount?: number | null;
		showcased?: boolean;
		canEditShowcase?: boolean;
		projectAdmin?: boolean;
		loading?: boolean;
		error?: string | null;
		inviteEmail?: string;
		inviteRole?: 'build' | 'prompt' | 'view';
		peopleError?: string | null;
		busyPeople?: boolean;
		invited?: InviteSent | null;
		activeDialog?: SettingsDialogKind | null;
		targets?: TransferTarget[];
		targetQuery?: string;
		selectedTarget?: string | null;
		confirmName?: string;
		renameName?: string;
		acting?: boolean;
		actError?: string | null;
		onOpenPeople?: () => void;
		onOpenSecrets?: () => void;
		onToggleShowcase?: (next: boolean) => void;
		onInviteEmailChange?: (value: string) => void;
		onInviteRoleChange?: (role: 'build' | 'prompt' | 'view') => void;
		onInviteSubmit?: (email: string, role: 'build' | 'prompt' | 'view') => void;
		onChangeRole?: (userId: string, role: 'admin' | 'member' | 'viewer', name: string) => void;
		onRemovePerson?: (userId: string, name: string) => void;
		onAccessChange?: (access: 'org' | 'members') => void;
		onOpenDialog?: (which: SettingsDialogKind) => void;
		onCloseDialog?: () => void;
		onTargetQueryChange?: (query: string) => void;
		onSelectTarget?: (orgId: string) => void;
		onConfirmNameChange?: (value: string) => void;
		onRenameNameChange?: (value: string) => void;
		onSubmitRename?: (name: string) => void;
		onSubmitTransfer?: (targetOrgId: string, confirmName: string) => void;
		onSubmitTakedown?: () => void;
		onSubmitDelete?: (confirmName: string) => void;
		onRetry?: () => void;
		class?: string;
	};

	let {
		mode,
		projectId,
		projectName,
		orgName,
		liveUrl = null,
		shownUrl = null,
		fileCount = 0,
		deployCount = 0,
		people = null,
		secretsCount = null,
		showcased = false,
		canEditShowcase = false,
		projectAdmin = false,
		loading = false,
		error = null,
		inviteEmail = $bindable(''),
		inviteRole = $bindable<'build' | 'prompt' | 'view'>('build'),
		peopleError = null,
		busyPeople = false,
		invited = null,
		activeDialog = null,
		targets = [],
		targetQuery = $bindable(''),
		selectedTarget = $bindable<string | null>(null),
		confirmName = $bindable(''),
		renameName = $bindable(''),
		acting = false,
		actError = null,
		onOpenPeople,
		onOpenSecrets,
		onToggleShowcase,
		onInviteEmailChange,
		onInviteRoleChange,
		onInviteSubmit,
		onChangeRole,
		onRemovePerson,
		onAccessChange,
		onOpenDialog,
		onCloseDialog,
		onTargetQueryChange,
		onSelectTarget,
		onConfirmNameChange,
		onRenameNameChange,
		onSubmitRename,
		onSubmitTransfer,
		onSubmitTakedown,
		onSubmitDelete,
		onRetry,
		class: className = '',
	}: TeamSettingsPanelProps = $props();

	let copiedInvite = $state(false);
	let copyTimer: ReturnType<typeof setTimeout> | undefined;

	const roleOptions = $derived([
		{ value: 'admin', label: m.people_role_admin() },
		{ value: 'member', label: m.people_role_member() },
		{ value: 'viewer', label: m.people_role_viewer() },
	]);

	const inviteRoleOptions = $derived([
		{ value: 'build', label: m.people_role_admin() },
		{ value: 'prompt', label: m.people_role_member() },
		{ value: 'view', label: m.people_role_viewer() },
	]);

	const peopleCount = $derived(
		people ? people.people.filter((one) => one.project_role || one.is_owner).length : 0,
	);

	const inviteDays = $derived(
		invited?.expiresAt ? Math.max(1, Math.round((Date.parse(invited.expiresAt) - Date.now()) / 86_400_000)) : 7,
	);

	const displayUrl = $derived(shownUrl ?? (liveUrl ? liveUrl.replace(/^https?:\/\//, '').replace(/\/$/, '') : ''));

	async function copyInviteLink() {
		if (!invited?.path) return;
		const full =
			typeof window !== 'undefined' && !invited.path.startsWith('http')
				? `${window.location.origin}${invited.path}`
				: invited.path;
		try {
			await navigator.clipboard.writeText(full);
			copiedInvite = true;
			clearTimeout(copyTimer);
			copyTimer = setTimeout(() => {
				copiedInvite = false;
			}, 1600);
		} catch {
			copiedInvite = false;
		}
	}

	function handleInvite(event: SubmitEvent) {
		event.preventDefault();
		const cleaned = inviteEmail.trim();
		if (!cleaned) return;
		onInviteSubmit?.(cleaned, inviteRole);
	}
</script>

<section
	class={`ts-root ${className}`.trim()}
	aria-label={mode === 'people' ? m.people_title() : m.project_settings()}
>
	{#if loading}
		<StateBanner kind="loading" />
	{:else if error}
		<StateBanner
			kind="error"
			title={mode === 'people' ? m.people_title() : m.project_settings()}
			detail={sanitizeUiError(error, m.action_failed())}
			actionLabel={onRetry ? m.action_retry() : undefined}
			onAction={onRetry}
		/>
	{:else if mode === 'people'}
		{#if !people}
			<StateBanner kind="empty" title={m.people_title()} detail={m.people_note()} />
		{:else}
			{#if invited}
				<div class="ts-invite-banner" role="status">
					<div class="ts-invite-copy">
						<span class="ts-invite-title">{m.pb_invite_sent()}</span>
						<span class="ts-invite-sub">
							{m.pb_invite_sent_to({ email: invited.email, days: inviteDays })}
						</span>
					</div>
					{#if invited.path}
						<Button variant="secondary" size="sm" onclick={() => void copyInviteLink()}>
							<span class="ts-copy-stack" aria-hidden="true">
								<span class="ts-copy-glyph" data-shown={!copiedInvite ? 'true' : undefined}>
									<Icon icon={Copy} size={13} />
								</span>
								<span class="ts-copy-glyph" data-shown={copiedInvite ? 'true' : undefined}>
									<Icon icon={Check} size={13} />
								</span>
							</span>
							<span>{m.workspace_copy_link()}</span>
						</Button>
					{/if}
				</div>
			{/if}

			{#if projectAdmin}
				<form class="ts-form-card" onsubmit={handleInvite}>
					<div class="ts-invite-fields">
						<Input
							type="email"
							autocomplete="email"
							label={m.people_email()}
							bind:value={inviteEmail}
							error={peopleError ? sanitizeUiError(peopleError, m.action_failed()) : undefined}
							oninput={(val) => onInviteEmailChange?.(val)}
						/>
						<Select
							label={m.people_invite_as()}
							options={inviteRoleOptions}
							bind:value={inviteRole}
							onchange={(val) => onInviteRoleChange?.(val as 'build' | 'prompt' | 'view')}
						/>
					</div>
					<div class="ts-card-foot" data-count="1">
						<Button
							type="submit"
							variant="primary"
							size="sm"
							loading={busyPeople}
							disabled={!inviteEmail.trim()}
						>
							<span>{m.people_invite()}</span>
						</Button>
					</div>
				</form>

				<div class="ts-access-row">
					<span class="ts-access-label">{m.people_access()}</span>
					<Segmented
						ariaLabel={m.people_access()}
						size="sm"
						options={[
							{ value: 'org', label: m.people_access_org({ workspace: orgName }) },
							{ value: 'members', label: m.people_access_members() },
						]}
						value={people.access}
						onchange={(val) => onAccessChange?.(val as 'org' | 'members')}
					/>
				</div>
			{/if}

			<ul class="ts-member-list" aria-label={m.people_title()}>
				{#each people.people as person (person.user_id)}
					{@const initial = [...person.name][0]?.toUpperCase() ?? '?'}
					{@const meta = [
						person.email ? maskAddress(person.email) : null,
						person.is_owner ? m.people_started_it() : null,
					]
						.filter(Boolean)
						.join(' · ')}
					<li class="ts-member-row">
						<span class="ts-avatar" aria-hidden="true">{initial}</span>
						<div class="ts-member-copy">
							<div class="ts-member-name-row">
								<span class="ts-member-name">{person.name}</span>
								{#if person.user_id === people.me}
									<Badge tone="neutral">{m.workspace_you()}</Badge>
								{/if}
							</div>
							{#if meta}
								<span class="ts-member-meta">{meta}</span>
							{/if}
						</div>
						<div class="ts-member-ctrl">
							{#if projectAdmin && !person.is_owner}
								<div class="ts-role-select">
									<Select
										label={m.people_role_of({ name: person.name })}
										options={person.project_role
											? roleOptions
											: [
													{
														value: '',
														label:
															people.access === 'org'
																? m.people_via_workspace()
																: m.people_not_added(),
													},
													...roleOptions,
												]}
										value={person.project_role ?? ''}
										onchange={(role) =>
											role &&
											onChangeRole?.(
												person.user_id,
												role as 'admin' | 'member' | 'viewer',
												person.name,
											)}
									/>
								</div>
								{#if person.project_role && onRemovePerson}
									<Button
										variant="ghost"
										size="sm"
										iconOnly
										ariaLabel={m.people_remove({ name: person.name })}
										onclick={() => onRemovePerson(person.user_id, person.name)}
									>
										<Icon icon={UserMinus} size={14} />
									</Button>
								{/if}
							{:else}
								<Badge tone="neutral">
									{person.is_owner
										? m.people_owner()
										: person.project_role
											? (roleOptions.find((one) => one.value === person.project_role)?.label ??
												person.project_role)
											: people.access === 'org'
												? m.people_via_workspace()
												: m.people_not_added()}
								</Badge>
							{/if}
						</div>
					</li>
				{/each}
			</ul>

			<p class="ts-note">{m.people_note()}</p>
		{/if}
	{:else}
		<Card padding="none">
			<SettingRow title={m.projects_rename_title()} hint={projectName}>
				{#snippet control()}
					<Button variant="secondary" size="sm" onclick={() => onOpenDialog?.('rename')}>
						<Icon icon={Pencil} size={13} />
						<span>{m.projects_rename()}</span>
					</Button>
				{/snippet}
			</SettingRow>

			{#if people && onOpenPeople}
				<SettingRow title={m.people_title()} hint={m.people_summary({ count: peopleCount })}>
					{#snippet control()}
						<Button variant="secondary" size="sm" onclick={onOpenPeople}>
							<Icon icon={Users} size={13} />
							<span>{m.settings_manage()}</span>
						</Button>
					{/snippet}
				</SettingRow>
			{/if}

			{#if secretsCount !== null && onOpenSecrets}
				<SettingRow
					title={m.env_title()}
					hint={secretsCount === 1 ? m.env_summary_one() : m.env_summary({ count: secretsCount })}
				>
					{#snippet control()}
						<Button variant="secondary" size="sm" onclick={onOpenSecrets}>
							<Icon icon={KeyRound} size={13} />
							<span>{m.settings_manage()}</span>
						</Button>
					{/snippet}
				</SettingRow>
			{/if}

			{#if liveUrl && onToggleShowcase}
				<SettingRow
					title={m.pb_visibility_row()}
					hint={showcased ? m.pb_public_detail() : m.pb_unlisted_detail()}
				>
					{#snippet control()}
						<Switch
							checked={showcased}
							disabled={!canEditShowcase}
							label={m.pb_visibility_row()}
							onchange={(next) => onToggleShowcase(next)}
						/>
					{/snippet}
				</SettingRow>
			{/if}
		</Card>

		{#if projectAdmin}
			<div class="ts-sec">
				<h3 class="ts-sec-title">{m.settings_ownership()}</h3>
				<Card padding="none">
					<SettingRow
						title={m.settings_transfer()}
						hint={m.settings_transfer_body({ name: projectName })}
					>
						{#snippet control()}
							<Button variant="secondary" size="sm" onclick={() => onOpenDialog?.('transfer')}>
								<span>{m.settings_transfer_action()}</span>
							</Button>
						{/snippet}
					</SettingRow>

					<SettingRow
						title={m.settings_takedown()}
						hint={liveUrl ? m.settings_takedown_body() : m.settings_takedown_not_live()}
					>
						{#snippet control()}
							{#if liveUrl}
								<Button variant="secondary" size="sm" onclick={() => onOpenDialog?.('takedown')}>
									<span>{m.settings_takedown_action()}</span>
								</Button>
							{/if}
						{/snippet}
					</SettingRow>

					<SettingRow title={m.settings_delete()} hint={m.settings_delete_body()}>
						{#snippet control()}
							<Button variant="danger" size="sm" onclick={() => onOpenDialog?.('delete')}>
								<Icon icon={Trash2} size={13} />
								<span>{m.settings_delete_action()}</span>
							</Button>
						{/snippet}
					</SettingRow>
				</Card>
			</div>
		{/if}

		<Dialog
			open={activeDialog === 'rename'}
			title={m.projects_rename_title()}
			size="sm"
			onclose={onCloseDialog}
		>
			<Input
				label={m.projects_rename_label()}
				bind:value={renameName}
				autocomplete="off"
				error={actError ? sanitizeUiError(actError, m.action_failed()) : undefined}
				oninput={(val) => onRenameNameChange?.(val)}
			/>
			{#snippet footer()}
				<div class="ts-dlg-foot" data-count="2">
					<Button variant="ghost" size="sm" onclick={onCloseDialog}>
						<span>{m.action_cancel()}</span>
					</Button>
					<Button
						variant="primary"
						size="sm"
						loading={acting}
						disabled={!renameName.trim() || renameName.trim() === projectName}
						onclick={() => onSubmitRename?.(renameName.trim())}
					>
						<span>{m.workspace_rename_save()}</span>
					</Button>
				</div>
			{/snippet}
		</Dialog>

		<Dialog
			open={activeDialog === 'transfer'}
			title={m.transfer_title({ name: projectName })}
			subtitle={m.transfer_body()}
			size="md"
			onclose={onCloseDialog}
		>
			<div class="ts-dlg-body">
				<Input
					type="search"
					placeholder={m.transfer_search()}
					bind:value={targetQuery}
					oninput={(val) => onTargetQueryChange?.(val)}
				/>
				{#if targets.length > 0}
					<div class="ts-target-list" role="radiogroup" aria-label={m.transfer_to()}>
						{#each targets as one (one.id)}
							<label class="ts-target-row" data-selected={selectedTarget === one.id ? 'true' : undefined}>
								<input
									type="radio"
									name="transfer-target"
									value={one.id}
									checked={selectedTarget === one.id}
									onchange={() => {
										selectedTarget = one.id;
										onSelectTarget?.(one.id);
									}}
								/>
								<span class="ts-target-name">{one.name}</span>
								{#if one.owner_name}
									<span class="ts-target-owner">{m.transfer_owner({ name: one.owner_name })}</span>
								{/if}
							</label>
						{/each}
					</div>
				{:else}
					<p class="ts-note">{m.transfer_none()}</p>
				{/if}

				<Input
					label={m.confirm_type_name({ name: projectName })}
					bind:value={confirmName}
					autocomplete="off"
					error={actError ? sanitizeUiError(actError, m.action_failed()) : undefined}
					oninput={(val) => onConfirmNameChange?.(val)}
				/>
			</div>
			{#snippet footer()}
				<div class="ts-dlg-foot" data-count="2">
					<Button variant="ghost" size="sm" onclick={onCloseDialog}>
						<span>{m.action_cancel()}</span>
					</Button>
					<Button
						variant="primary"
						size="sm"
						loading={acting}
						disabled={!selectedTarget || confirmName.trim() !== projectName}
						onclick={() => selectedTarget && onSubmitTransfer?.(selectedTarget, confirmName.trim())}
					>
						<span>{m.transfer_send()}</span>
					</Button>
				</div>
			{/snippet}
		</Dialog>

		<Dialog
			open={activeDialog === 'takedown'}
			title={m.takedown_title({ name: projectName })}
			subtitle={m.takedown_body({ address: displayUrl })}
			size="sm"
			onclose={onCloseDialog}
		>
			<div class="ts-dlg-body">
				<p class="ts-note">
					<strong>{m.takedown_stays()}</strong> ·
					{m.takedown_stays_body({ files: fileCount, deploys: deployCount })}
				</p>
				<p class="ts-note">{m.takedown_back()}</p>
				{#if actError}
					<StateBanner
						kind="error"
						title={m.settings_takedown()}
						detail={sanitizeUiError(actError, m.action_failed())}
					/>
				{/if}
			</div>
			{#snippet footer()}
				<div class="ts-dlg-foot" data-count="2">
					<Button variant="ghost" size="sm" onclick={onCloseDialog}>
						<span>{m.takedown_keep()}</span>
					</Button>
					<Button variant="danger" size="sm" loading={acting} onclick={onSubmitTakedown}>
						<span>{m.settings_takedown()}</span>
					</Button>
				</div>
			{/snippet}
		</Dialog>

		<Dialog
			open={activeDialog === 'delete'}
			title={m.delete_title({ name: projectName })}
			subtitle={m.delete_body()}
			size="md"
			onclose={onCloseDialog}
		>
			<div class="ts-dlg-body">
				<div class="ts-export-tip">
					<span class="ts-export-tip-text">{m.delete_export_first()}</span>
					<Button variant="secondary" size="sm" href={`/projects/${projectId}/export`}>
						<Icon icon={Download} size={13} />
						<span>{m.workspace_export()}</span>
					</Button>
				</div>

				<Input
					label={m.confirm_type_name({ name: projectName })}
					bind:value={confirmName}
					autocomplete="off"
					error={actError ? sanitizeUiError(actError, m.action_failed()) : undefined}
					oninput={(val) => onConfirmNameChange?.(val)}
				/>
			</div>
			{#snippet footer()}
				<div class="ts-dlg-foot" data-count="2">
					<Button variant="ghost" size="sm" onclick={onCloseDialog}>
						<span>{m.action_cancel()}</span>
					</Button>
					<Button
						variant="danger"
						size="sm"
						loading={acting}
						disabled={confirmName.trim() !== projectName}
						onclick={() => onSubmitDelete?.(confirmName.trim())}
					>
						<span>{m.delete_forever()}</span>
					</Button>
				</div>
			{/snippet}
		</Dialog>
	{/if}
</section>

<style>
	.ts-root {
		container-type: inline-size;
		display: flex;
		width: 100%;
		min-width: 0;
		flex-direction: column;
		gap: 14px;
		color: var(--nv-text);
	}

	.ts-sec {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.ts-sec-title {
		margin: 0;
		font-size: var(--nv-text-meta);
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.04em;
		color: var(--nv-text-3);
	}

	.ts-invite-banner {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding: 12px 14px;
		border-radius: var(--nv-r-lg);
		border: 1px solid color-mix(in oklab, var(--nv-accent) 35%, transparent);
		background: var(--nv-accent-soft);
	}

	.ts-invite-copy {
		display: flex;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
		flex: 1;
	}

	.ts-invite-title {
		font-size: var(--nv-text-body);
		font-weight: 600;
		color: var(--nv-text);
	}

	.ts-invite-sub {
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-2);
		overflow-wrap: anywhere;
	}

	.ts-copy-stack {
		display: grid;
		place-items: center;
	}

	.ts-copy-glyph {
		grid-area: 1 / 1;
		display: inline-flex;
		opacity: 0;
		transition: opacity var(--nv-dur-base) var(--nv-ease-out);
	}

	.ts-copy-glyph[data-shown='true'] {
		opacity: 1;
	}

	.ts-form-card {
		display: flex;
		flex-direction: column;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.ts-invite-fields {
		display: grid;
		grid-template-columns: minmax(0, 1.4fr) minmax(0, 1fr);
		gap: 12px;
		padding: 14px;
	}

	.ts-card-foot,
	.ts-dlg-foot {
		display: flex;
		justify-content: flex-end;
		gap: 8px;
		width: 100%;
	}

	.ts-card-foot {
		padding: 10px 14px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.ts-card-foot :global(.nv-btn[data-variant='primary']:disabled),
	.ts-dlg-foot :global(.nv-btn[data-variant='primary']:disabled) {
		background: var(--nv-surface-2);
		border-color: var(--nv-border);
		color: var(--nv-text-3);
		opacity: 1;
	}

	.ts-access-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
	}

	.ts-access-row :global(.nv-seg) {
		background: var(--nv-rail);
	}

	.ts-access-row :global(.nv-seg-opt[data-active='true']) {
		background: var(--nv-elevated);
		border-color: var(--nv-border-strong);
		color: var(--nv-text);
		box-shadow: var(--nv-specular), var(--nv-shadow-card);
	}

	:global([data-nv-root]:not([data-theme='light'])) .ts-access-row :global(.nv-seg-opt[data-active='true']) {
		background: var(--nv-surface-2);
		border-color: var(--nv-border-strong);
		color: var(--nv-text);
		box-shadow: var(--nv-specular), var(--nv-shadow-card);
	}

	.ts-access-label {
		font-size: var(--nv-text-body);
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.ts-member-list {
		display: flex;
		flex-direction: column;
		margin: 0;
		padding: 0;
		list-style: none;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.ts-member-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 10px;
		padding: 12px 14px;
		border-bottom: 1px solid var(--nv-border);
	}

	.ts-member-row:last-child {
		border-bottom: 0;
	}

	.ts-avatar {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 34px;
		height: 34px;
		flex-shrink: 0;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		font-size: var(--nv-text-control);
		font-weight: 600;
		color: var(--nv-text);
	}

	.ts-member-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.ts-member-name-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px;
	}

	.ts-member-name {
		font-size: var(--nv-text-body);
		font-weight: 600;
		color: var(--nv-text);
	}

	.ts-member-meta {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
		overflow-wrap: anywhere;
	}

	.ts-member-ctrl {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-shrink: 0;
	}

	.ts-role-select {
		width: 176px;
	}

	.ts-dlg-body {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.ts-target-list {
		display: flex;
		max-height: 200px;
		flex-direction: column;
		overflow-y: auto;
		overscroll-behavior: contain;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.ts-target-row {
		display: flex;
		align-items: center;
		gap: 10px;
		min-height: 44px;
		padding: 8px 12px;
		border-bottom: 1px solid var(--nv-border);
		cursor: pointer;
	}

	.ts-target-row:last-child {
		border-bottom: 0;
	}

	.ts-target-row[data-selected='true'] {
		background: var(--nv-accent-soft);
	}

	.ts-target-name {
		min-width: 0;
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-body);
		color: var(--nv-text);
	}

	.ts-target-owner {
		flex-shrink: 0;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.ts-export-tip {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding: 10px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.ts-export-tip-text {
		font-size: var(--nv-text-body);
		color: var(--nv-text-2);
	}

	.ts-note {
		margin: 0;
		font-size: var(--nv-text-meta);
		line-height: 1.45;
		color: var(--nv-text-3);
	}

	@container (max-width: 520px) {
		.ts-invite-fields {
			grid-template-columns: minmax(0, 1fr);
		}
	}

	@container (max-width: 480px) {
		.ts-root :global(.nv-input),
		.ts-root :global(.nv-sel) {
			font-size: 16px;
			min-height: 44px;
		}

		.ts-access-row {
			flex-direction: column;
			align-items: stretch;
			gap: 8px;
		}

		.ts-invite-banner {
			flex-direction: column;
			align-items: stretch;
		}

		.ts-invite-banner :global(.nv-btn) {
			width: 100%;
			min-height: 44px;
			border-radius: var(--nv-r-md);
		}

		.ts-root :global(.sr-row:not(:has(.nv-switch))) {
			flex-direction: column;
			align-items: stretch;
			gap: 10px;
			padding: 14px;
		}

		.ts-root :global(.sr-row:not(:has(.nv-switch)) .sr-ctrl) {
			display: grid;
			grid-template-columns: minmax(0, 1fr);
			width: 100%;
		}

		.ts-root :global(.sr-row:not(:has(.nv-switch)) .sr-ctrl .nv-btn) {
			width: 100%;
			min-height: 44px;
			height: auto;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
		}

		.ts-export-tip {
			flex-direction: column;
			align-items: stretch;
		}

		.ts-export-tip :global(.nv-btn) {
			width: 100%;
			min-height: 44px;
			border-radius: var(--nv-r-md);
		}
	}

	@container (max-width: 440px) {
		.ts-member-ctrl {
			width: 100%;
		}

		.ts-role-select {
			flex: 1;
			width: auto;
		}

		.ts-card-foot[data-count='1'] {
			display: grid;
			grid-template-columns: minmax(0, 1fr);
		}

		.ts-dlg-foot[data-count='2'] {
			display: grid;
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.ts-card-foot :global(.nv-btn),
		.ts-dlg-foot :global(.nv-btn),
		.ts-member-ctrl :global(.nv-btn) {
			width: 100%;
			min-height: 44px;
			height: auto;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
		}

		.ts-member-ctrl :global(.nv-btn[data-icon-only='true']) {
			width: 44px;
			min-width: 44px;
		}

		.ts-root :global(.nv-seg-opt) {
			min-height: 44px;
			height: auto;
			font-size: var(--nv-text-control);
		}
	}

	@media (prefers-reduced-motion: no-preference) {
		.ts-copy-glyph {
			transform: scale(0.45);
			filter: blur(3px);
			transition:
				opacity var(--nv-dur-base) var(--nv-ease-out),
				transform var(--nv-dur-base) var(--nv-ease-out),
				filter var(--nv-dur-base) var(--nv-ease-out);
		}

		.ts-copy-glyph[data-shown='true'] {
			transform: scale(1);
			filter: blur(0);
		}
	}
</style>
