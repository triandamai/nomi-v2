<script lang="ts">
	import type { Snippet } from 'svelte';
	import {
		ArrowLeft,
		ArrowUpRight,
		ChevronLeft,
		Download,
		FolderInput,
		Layers,
		Link2,
		MoreHorizontal,
		Pencil,
		Pin,
		PinOff,
		Plus,
		Share2,
		SlidersHorizontal,
		Trash2,
	} from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type { CrewId } from '$lib/ds/agents/crew';
	import type { AgentShapeName, AgentTone } from '$lib/agentShapes';
	import type { ChatAction } from '$lib/chat/header.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';

	type CrewBadgeItem = {
		agent: CrewId;
		shape?: AgentShapeName;
		tone?: AgentTone;
		name: string;
		role?: string;
	};

	type Props = {
		agent: CrewId;
		shape?: AgentShapeName;
		tone?: AgentTone;
		label: string;
		srTitle?: string;
		participants?: CrewId[];
		groupMembers?: CrewBadgeItem[];
		addableCrew?: CrewBadgeItem[];
		crewName?: (cid: CrewId) => string;
		working?: boolean;
		backHref?: string;
		parentBack?: { href: string; label: string } | null;
		activeApp?: { name: string; href: string } | null;
		canLinkApp?: boolean;
		canShare?: boolean;
		pinned?: boolean;
		hasProjects?: boolean;
		renaming?: boolean;
		renameValue?: string;
		customAgent?: boolean;
		onManageAgent?: () => void;
		onAddCrew?: (name: string) => void;
		onAction?: (action: ChatAction) => void;
		onRenameCommit?: (next: string) => void;
		onRenameCancel?: () => void;
		rightExtra?: Snippet;
	};

	let {
		agent,
		shape,
		tone,
		label,
		srTitle,
		participants = [],
		groupMembers = [],
		addableCrew = [],
		crewName = (cid) => cid.charAt(0).toUpperCase() + cid.slice(1),
		working = false,
		backHref,
		parentBack = null,
		activeApp = null,
		canLinkApp = false,
		canShare = false,
		pinned = false,
		hasProjects = false,
		renaming = false,
		renameValue = $bindable(''),
		customAgent = false,
		onManageAgent,
		onAddCrew,
		onAction,
		onRenameCommit,
		onRenameCancel,
		rightExtra,
	}: Props = $props();

	let openPopover = $state<'menu' | 'crew' | null>(null);
	let renameInput = $state<HTMLInputElement>();

	const resolvedMembers = $derived<CrewBadgeItem[]>(
		groupMembers.length > 0
			? groupMembers
			: participants.map((cid) => ({ agent: cid, name: crewName(cid) })),
	);
	const isGroupChat = $derived(resolvedMembers.length > 1);

	$effect(() => {
		if (!openPopover) return;
		const onKey = (event: KeyboardEvent) => {
			if (event.key === 'Escape') {
				event.preventDefault();
				openPopover = null;
			}
		};
		window.addEventListener('keydown', onKey);
		return () => window.removeEventListener('keydown', onKey);
	});

	$effect(() => {
		if (renaming) {
			requestAnimationFrame(() => {
				renameInput?.focus();
				renameInput?.select();
			});
		}
	});

	function pick(action: ChatAction) {
		openPopover = null;
		onAction?.(action);
	}
</script>

{#if openPopover}
	<div class="ctb-backdrop" role="presentation" onclick={() => (openPopover = null)}></div>
{/if}

<header class="ctb-bar">
	{#if srTitle && srTitle !== label}
		<span class="sr-only">{srTitle}</span>
	{/if}

	<div class="ctb-side">
		{#if backHref}
			<a href={backHref} class="ctb-icon-btn" aria-label="Back">
				<Icon icon={ChevronLeft} size={18} />
			</a>
		{:else if parentBack}
			<a href={parentBack.href} class="ctb-parent">
				<Icon icon={ArrowLeft} size={14} />
				<span>{parentBack.label}</span>
			</a>
		{/if}

		<button
			type="button"
			class="ctb-icon-btn"
			aria-label={m.chat_share_whole()}
			title={canShare ? m.chat_share_whole() : 'Send a message first to share'}
			disabled={!canShare}
			onclick={() => canShare && pick('share')}
		>
			<Icon icon={Share2} size={16} />
		</button>

		{#if activeApp}
			<a href={activeApp.href} class="ctb-app-pill" aria-label="Open {activeApp.name}">
				<Icon icon={Layers} size={13} />
				<span>{activeApp.name}</span>
				<Icon icon={ArrowUpRight} size={12} />
			</a>
		{:else if canLinkApp && onAction}
			<button type="button" class="ctb-link-btn" onclick={() => pick('move')}>
				<Icon icon={Link2} size={13} />
				<span>Link app</span>
			</button>
		{/if}
	</div>

	<div class="ctb-center">
		<div class="ctb-popover-anchor">
			{#if renaming}
				<form
					class="ctb-identity"
					onsubmit={(e) => {
						e.preventDefault();
						onRenameCommit?.(renameValue);
					}}
				>
					<Mascot {agent} {shape} {tone} size={32} live mood={working ? 'thinking' : 'idle'} />
					<input
						bind:this={renameInput}
						bind:value={renameValue}
						type="text"
						aria-label={m.rename_label()}
						class="ctb-rename-input outline-none"
						onblur={() => onRenameCommit?.(renameValue)}
						onkeydown={(e) => {
							if (e.key === 'Escape') {
								e.preventDefault();
								onRenameCancel?.();
							}
						}}
					/>
				</form>
			{:else if isGroupChat}
				<button
					type="button"
					class="ctb-identity ctb-identity-btn"
					aria-haspopup="menu"
					aria-expanded={openPopover === 'crew'}
					onclick={() => (openPopover = openPopover === 'crew' ? null : 'crew')}
				>
					<span class="ctb-stack" aria-hidden="true">
						{#each resolvedMembers.slice(0, 3) as member, idx (idx)}
							<span class="ctb-stack-item">
								<Mascot
									agent={member.agent}
									shape={member.shape}
									tone={member.tone}
									size={32}
									live
									mood={working ? 'thinking' : 'idle'}
								/>
							</span>
						{/each}
					</span>
					<span class="ctb-name">{label}</span>
				</button>
				{#if openPopover === 'crew'}
					<div class="ctb-menu ctb-menu-center" role="menu" aria-label="Crew in this group">
						<span class="ctb-pop-head">In this group · {resolvedMembers.length}</span>
						{#each resolvedMembers as member, idx (idx)}
							<div class="ctb-member-row">
								<Mascot agent={member.agent} shape={member.shape} tone={member.tone} size={20} live />
								<span class="ctb-member-copy">
									<span class="ctb-member-name">{member.name}</span>
									{#if member.role}
										<span class="ctb-member-role">{member.role}</span>
									{/if}
								</span>
							</div>
						{/each}
						{#if onAddCrew && addableCrew.length > 0}
							<span class="ctb-divider" role="separator"></span>
							<span class="ctb-pop-head">Add to group</span>
							<div class="ctb-add-list" data-nv-scroll>
								{#each addableCrew as candidate (candidate.name)}
									<button
										type="button"
										role="menuitem"
										class="ctb-item"
										onclick={() => {
											openPopover = null;
											onAddCrew(candidate.name);
										}}
									>
										<Mascot agent={candidate.agent} shape={candidate.shape} tone={candidate.tone} size={20} live />
										<span class="ctb-item-label">{candidate.name}</span>
										<Icon icon={Plus} size={13} />
									</button>
								{/each}
							</div>
						{/if}
					</div>
				{/if}
			{:else}
				<div class="ctb-identity">
					<Mascot {agent} {shape} {tone} size={32} live mood={working ? 'thinking' : 'idle'} />
					<span class="ctb-name">{label}</span>
				</div>
			{/if}
		</div>
	</div>

	<div class="ctb-side ctb-side-right">
		{@render rightExtra?.()}
		{#if onAction || (customAgent && onManageAgent)}
			<div class="ctb-popover-anchor">
				<button
					type="button"
					class="ctb-icon-btn"
					aria-label={m.chat_options()}
					title={m.chat_options()}
					aria-haspopup="menu"
					aria-expanded={openPopover === 'menu'}
					onclick={() => (openPopover = openPopover === 'menu' ? null : 'menu')}
				>
					<Icon icon={MoreHorizontal} size={16} />
				</button>
				{#if openPopover === 'menu'}
					<div class="ctb-menu" role="menu" aria-label={m.chat_options()}>
						{#if customAgent && onManageAgent}
							<button
								type="button"
								role="menuitem"
								class="ctb-item"
								onclick={() => {
									openPopover = null;
									onManageAgent();
								}}
							>
								<Icon icon={SlidersHorizontal} size={14} />
								<span class="ctb-item-label">Crew settings</span>
							</button>
							{#if onAction}
								<span class="ctb-divider" role="separator"></span>
							{/if}
						{/if}
						{#if onAction}
							<button type="button" role="menuitem" class="ctb-item" onclick={() => pick('rename')}>
								<Icon icon={Pencil} size={14} />
								<span class="ctb-item-label">{m.chat_rename()}</span>
							</button>
							<button type="button" role="menuitem" class="ctb-item" onclick={() => pick('pin')}>
								<Icon icon={pinned ? PinOff : Pin} size={14} />
								<span class="ctb-item-label">{pinned ? m.chat_unpin() : m.chat_pin()}</span>
							</button>
							{#if hasProjects}
								<button type="button" role="menuitem" class="ctb-item" onclick={() => pick('move')}>
									<Icon icon={FolderInput} size={14} />
									<span class="ctb-item-label">{m.chat_move()}</span>
								</button>
							{/if}
							<button type="button" role="menuitem" class="ctb-item" onclick={() => pick('export')}>
								<Icon icon={Download} size={14} />
								<span class="ctb-item-label">{m.chat_export()}</span>
							</button>
							<button type="button" role="menuitem" class="ctb-item" onclick={() => pick('share')}>
								<Icon icon={Share2} size={14} />
								<span class="ctb-item-label">{m.chat_share_whole()}</span>
							</button>
							<span class="ctb-divider" role="separator"></span>
							<button type="button" role="menuitem" class="ctb-item ctb-item-danger" onclick={() => pick('delete')}>
								<Icon icon={Trash2} size={14} />
								<span class="ctb-item-label">{m.chat_delete()}</span>
							</button>
						{/if}
					</div>
				{/if}
			</div>
		{/if}
	</div>
</header>

<style>
	.ctb-backdrop {
		position: fixed;
		inset: 0;
		z-index: 40;
	}

	.ctb-bar {
		display: grid;
		grid-template-columns: 1fr auto 1fr;
		align-items: center;
		gap: 10px;
		min-height: 70px;
		flex-shrink: 0;
		padding: 10px 18px 4px;
		background: transparent;
		position: relative;
		z-index: 50;
	}

	.ctb-side {
		display: flex;
		align-items: center;
		gap: 6px;
		min-width: 0;
	}

	.ctb-side-right {
		justify-content: flex-end;
	}

	.ctb-center {
		display: flex;
		align-items: center;
		justify-content: center;
		min-width: 0;
	}

	.ctb-identity {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 2px;
		border: 0;
		background: transparent;
		padding: 2px 8px;
		border-radius: 12px;
	}

	.ctb-identity-btn {
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease;
	}

	.ctb-identity-btn:hover {
		background: var(--nv-surface-2);
	}

	.ctb-name {
		font-size: 13px;
		font-weight: 600;
		letter-spacing: -0.01em;
		line-height: 1.25;
		color: var(--nv-text);
		max-width: min(260px, 50vw);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ctb-rename-input {
		width: 180px;
		max-width: 44vw;
		padding: 2px 8px;
		border-radius: 8px;
		border: 1px solid var(--nv-accent);
		background: var(--nv-surface);
		font-size: 13px;
		font-weight: 600;
		text-align: center;
		color: var(--nv-text);
	}

	.ctb-stack {
		display: inline-flex;
		align-items: center;
		flex-shrink: 0;
	}

	.ctb-stack-item {
		display: inline-flex;
		align-items: center;
		justify-content: center;
	}

	.ctb-stack-item + .ctb-stack-item {
		margin-left: -10px;
	}

	.ctb-parent {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		padding: 5px 10px;
		border-radius: 999px;
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-weight: 500;
		text-decoration: none;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.ctb-parent:hover {
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.ctb-icon-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		border-radius: 999px;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		text-decoration: none;
		cursor: pointer;
		flex-shrink: 0;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	.ctb-icon-btn:hover:not(:disabled) {
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.ctb-icon-btn:active:not(:disabled) {
		transform: scale(0.94);
	}

	.ctb-icon-btn:disabled {
		opacity: 0.35;
		cursor: default;
	}

	.ctb-app-pill {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 30px;
		max-width: 190px;
		padding: 0 10px;
		border-radius: 999px;
		border: 1px solid color-mix(in oklab, var(--nv-accent) 32%, var(--nv-border));
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-size: 12px;
		font-weight: 600;
		text-decoration: none;
		transition: opacity var(--nv-dur-fast) ease;
	}

	.ctb-app-pill span {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ctb-app-pill:hover {
		opacity: 0.9;
	}

	.ctb-link-btn {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		height: 30px;
		padding: 0 10px;
		border-radius: 999px;
		border: 1px dashed var(--nv-border-strong);
		background: transparent;
		color: var(--nv-text-3);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
		transition: color var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease;
	}

	.ctb-link-btn:hover {
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.ctb-popover-anchor {
		position: relative;
	}

	.ctb-menu {
		position: absolute;
		top: calc(100% + 8px);
		right: 0;
		z-index: 60;
		width: 204px;
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: 6px;
		border-radius: 14px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-shadow-lg, 0 16px 40px rgba(0, 0, 0, 0.2));
		animation: ctb-pop var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ctb-menu-center {
		left: 50%;
		right: auto;
		translate: -50% 0;
		width: 244px;
		max-height: min(460px, 68dvh);
		overflow-y: auto;
	}

	@keyframes ctb-pop {
		from {
			opacity: 0;
			transform: translateY(-4px) scale(0.98);
		}
		to {
			opacity: 1;
			transform: translateY(0) scale(1);
		}
	}

	.ctb-pop-head {
		padding: 6px 10px 4px;
		font-size: 11px;
		font-weight: 600;
		color: var(--nv-text-3);
	}

	.ctb-member-row {
		display: flex;
		align-items: center;
		gap: 9px;
		padding: 6px 10px;
		border-radius: 8px;
		font-size: 13px;
		font-weight: 500;
		color: var(--nv-text);
	}

	.ctb-member-copy {
		display: flex;
		flex-direction: column;
		min-width: 0;
	}

	.ctb-member-name {
		font-size: 13px;
		font-weight: 500;
		color: var(--nv-text);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.ctb-member-role {
		font-size: 11px;
		font-weight: 400;
		color: var(--nv-text-3);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.ctb-add-list {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.ctb-item {
		display: flex;
		align-items: center;
		gap: 9px;
		width: 100%;
		padding: 8px 10px;
		border-radius: 9px;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 13px;
		font-weight: 500;
		text-align: left;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease;
	}

	.ctb-item:hover {
		background: var(--nv-surface-2);
	}

	.ctb-item-label {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ctb-item-danger {
		color: var(--nv-danger);
	}

	.ctb-item-danger:hover {
		background: var(--nv-danger-soft);
	}

	.ctb-divider {
		height: 1px;
		margin: 4px 6px;
		background: var(--nv-border);
	}

	@media (max-width: 767px) {
		.ctb-bar {
			padding: 8px 12px 2px;
		}
	}
</style>
