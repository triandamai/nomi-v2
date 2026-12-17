<script lang="ts">
	import {
		AtSign,
		Check,
		ChevronRight,
		Copy,
		Cpu,
		Download,
		FolderInput,
		List,
		Maximize2,
		Minimize2,
		Paperclip,
		Pencil,
		Pin,
		PinOff,
		Plus,
		RefreshCw,
		RotateCw,
		Share2,
		Sparkles,
		TextSelect,
		ThumbsDown,
		ThumbsUp,
		Trash2,
		X,
	} from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type { RenderedMessage } from '$lib/adapters/api';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import type { ChatAction } from '$lib/chat/header.svelte';
	import type { DislikeReason } from '$lib/ds/chat/DislikeFeedback.svelte';
	import type { RegenerateStyle } from '$lib/ds/thread/ReplyBar.svelte';
	import type { ComposerCrewOption, ComposerModelGroup, ComposerThinking } from '$lib/chat/AuraChatComposer.svelte';
	import type { MobileCrewMember } from '$lib/chat/MobileChatHeader.svelte';
	import type { Chip } from '$lib/chat/uploads.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';

	export type MobileSheetState =
		| { kind: 'chat' }
		| { kind: 'rename' }
		| { kind: 'reply'; message: RenderedMessage; latest: boolean; asked?: RenderedMessage }
		| { kind: 'regen'; message: RenderedMessage }
		| { kind: 'dislike'; message: RenderedMessage }
		| { kind: 'mine'; message: RenderedMessage; latest: boolean }
		| { kind: 'tools' }
		| { kind: 'model'; retry?: { message: RenderedMessage; reason: string } }
		| { kind: 'crew' }
		| { kind: 'group' };

	type ModelChoice = { key: string; label: string; source: string; chosen: boolean };

	type Props = {
		sheet: MobileSheetState | null;
		shownTitle: string;
		chatSubtitle: string;
		pinned: boolean;
		hasProjects: boolean;
		working: boolean;
		messageCount: number;
		models: ComposerModelGroup[];
		modelLabel?: string;
		thinking?: ComposerThinking;
		otherModels: ModelChoice[];
		creditsModel?: { key: string; label: string } | null;
		crew: ComposerCrewOption[];
		groupTitle?: string;
		groupMembers?: MobileCrewMember[];
		addableCrew?: MobileCrewMember[];
		feedbackShown: Record<string, 'liked' | 'disliked' | null>;
		replyDelete: { message: RenderedMessage; body: string } | null;
		deleteOpen: boolean;
		fileSheet: Chip | null;
		fileSheetDetail: string;
		formatTime: (iso: string) => string;
		speakerName: (message: RenderedMessage) => string;
		textOf: (message: RenderedMessage) => string;
		onAction: (action: ChatAction) => void;
		onRename: (next: string) => void;
		onRate: (message: RenderedMessage, next: 'liked' | 'disliked' | null) => void;
		onDislike: (message: RenderedMessage, feedback: { reasons: DislikeReason[]; note: string; includeChat: boolean }) => void;
		onCopy: (text: string) => void;
		onShareReply: (messageId: string) => void;
		onRegenerate: (messageId: string, style: RegenerateStyle) => void;
		onRegenerateWith: (messageId: string, modelKey: string) => void;
		onEditMessage: (messageId: string) => void;
		onSelectText: (messageId: string) => void;
		onAskDeleteReply: (message: RenderedMessage) => void;
		onConfirmDeleteReply: (message: RenderedMessage) => void;
		onCancelDeleteReply: () => void;
		onExportChat: () => void;
		onConfirmDeleteChat: () => void;
		onPickModel: (key: string, onCredits: boolean, retry?: { message: RenderedMessage; reason: string }) => void;
		onThinking?: (level: string) => void;
		onAttach?: () => void;
		onMentionCrew: (name: string) => void;
		onRetryFile: (chip: Chip) => void;
		onRemoveFile: (chip: Chip) => void;
	};

	let {
		sheet = $bindable<MobileSheetState | null>(null),
		shownTitle,
		chatSubtitle,
		pinned,
		hasProjects,
		working,
		messageCount,
		models,
		modelLabel,
		thinking,
		otherModels,
		creditsModel = null,
		crew,
		groupTitle = '',
		groupMembers = [],
		addableCrew = [],
		feedbackShown,
		replyDelete = $bindable<{ message: RenderedMessage; body: string } | null>(null),
		deleteOpen = $bindable(false),
		fileSheet = $bindable<Chip | null>(null),
		fileSheetDetail,
		formatTime,
		speakerName,
		textOf,
		onAction,
		onRename,
		onRate,
		onDislike,
		onCopy,
		onShareReply,
		onRegenerate,
		onRegenerateWith,
		onEditMessage,
		onSelectText,
		onAskDeleteReply,
		onConfirmDeleteReply,
		onCancelDeleteReply,
		onExportChat,
		onConfirmDeleteChat,
		onPickModel,
		onThinking,
		onAttach,
		onMentionCrew,
		onRetryFile,
		onRemoveFile,
	}: Props = $props();

	const renameId = $props.id();
	let renameDraft = $state('');
	let renameInput = $state<HTMLInputElement>();

	const REASONS: { key: DislikeReason; label: () => string }[] = [
		{ key: 'inaccurate', label: m.dislike_inaccurate },
		{ key: 'wrong_crew', label: m.dislike_wrong_crew },
		{ key: 'ignored', label: m.dislike_ignored },
		{ key: 'too_long', label: m.dislike_too_long },
		{ key: 'outdated', label: m.dislike_outdated },
		{ key: 'other', label: m.dislike_other },
	];

	let dislikeReasons = $state<DislikeReason[]>([]);
	let dislikeNote = $state('');
	let dislikeIncludeChat = $state(false);

	$effect(() => {
		if (sheet?.kind === 'rename') {
			renameDraft = shownTitle;
			requestAnimationFrame(() => {
				renameInput?.focus();
				renameInput?.select();
			});
		}
		if (sheet?.kind !== 'dislike') {
			dislikeReasons = [];
			dislikeNote = '';
			dislikeIncludeChat = false;
		}
	});

	function close() {
		sheet = null;
	}

	function closed(kind: MobileSheetState['kind']) {
		return () => {
			if (sheet?.kind === kind) sheet = null;
		};
	}

	function toggleDislikeReason(key: DislikeReason) {
		dislikeReasons = dislikeReasons.includes(key)
			? dislikeReasons.filter((one) => one !== key)
			: [...dislikeReasons, key];
	}

	const crewOnly = $derived(
		crew.filter(
			(option): option is Extract<ComposerCrewOption, { kind: 'crew' }> => option.kind === 'crew',
		),
	);
</script>

<Dialog open={sheet?.kind === 'chat'} title={shownTitle} subtitle={chatSubtitle} onclose={closed('chat')}>
	<div class="mcs-list">
		<button type="button" class="mcs-row" onclick={() => (sheet = { kind: 'rename' })}>
			<span class="mcs-row-ic"><Icon icon={Pencil} size={18} /></span>
			<span class="mcs-row-label">{m.chat_rename()}</span>
		</button>
		<button type="button" class="mcs-row" onclick={() => (close(), onAction('pin'))}>
			<span class="mcs-row-ic"><Icon icon={pinned ? PinOff : Pin} size={18} /></span>
			<span class="mcs-row-label">{pinned ? m.chat_unpin_top() : m.chat_pin_top()}</span>
		</button>
		{#if hasProjects}
			<button type="button" class="mcs-row" onclick={() => (close(), onAction('move'))}>
				<span class="mcs-row-ic"><Icon icon={FolderInput} size={18} /></span>
				<span class="mcs-row-label">{m.chat_move()}</span>
				<span class="mcs-row-chev"><Icon icon={ChevronRight} size={16} /></span>
			</button>
		{/if}
		<button type="button" class="mcs-row" onclick={() => (close(), onAction('export'))}>
			<span class="mcs-row-ic"><Icon icon={Download} size={18} /></span>
			<span class="mcs-row-label">{m.chat_export()}</span>
			<span class="mcs-row-meta">md</span>
			<span class="mcs-row-chev"><Icon icon={ChevronRight} size={16} /></span>
		</button>
		<button type="button" class="mcs-row" onclick={() => (close(), onAction('share'))}>
			<span class="mcs-row-ic"><Icon icon={Share2} size={18} /></span>
			<span class="mcs-row-label">{m.chat_share_whole()}</span>
		</button>
		<span class="mcs-divider" role="separator"></span>
		<button type="button" class="mcs-row mcs-row-danger" onclick={() => (close(), onAction('delete'))}>
			<span class="mcs-row-ic"><Icon icon={Trash2} size={18} /></span>
			<span class="mcs-row-label">{m.chat_delete()}</span>
		</button>
	</div>
</Dialog>

<Dialog open={sheet?.kind === 'rename'} title={m.chat_rename()} size="sm" onclose={closed('rename')}>
	<form
		class="mcs-form"
		onsubmit={(event) => {
			event.preventDefault();
			const next = renameDraft.trim();
			close();
			if (next) onRename(next);
		}}
	>
		<label class="mcs-label" for="{renameId}-name">{m.chat_rename_field()}</label>
		<input
			id="{renameId}-name"
			bind:this={renameInput}
			bind:value={renameDraft}
			type="text"
			required
			class="mcs-input outline-none"
		/>
		<Button type="submit" variant="primary" disabled={!renameDraft.trim()}>
			{m.chat_rename_save()}
		</Button>
	</form>
</Dialog>

{#if sheet?.kind === 'reply'}
	{@const reply = sheet}
	{@const liked =
		(reply.message.id in feedbackShown
			? feedbackShown[reply.message.id]
			: reply.message.my_feedback === 'up'
				? 'liked'
				: reply.message.my_feedback === 'down'
					? 'disliked'
					: null) === 'liked'}
	<Dialog
		open
		title={m.reply_sheet_title()}
		subtitle={`${speakerName(reply.message)} · ${formatTime(reply.message.created_at)}`}
		onclose={closed('reply')}
	>
		<div class="mcs-tiles">
			<button
				type="button"
				class="mcs-tile"
				data-active={liked ? 'true' : undefined}
				aria-pressed={liked}
				onclick={() => (onRate(reply.message, liked ? null : 'liked'), close())}
			>
				<Icon icon={ThumbsUp} size={18} />
				<span>{m.reply_good()}</span>
			</button>
			<button
				type="button"
				class="mcs-tile"
				onclick={() => (sheet = { kind: 'dislike', message: reply.message })}
			>
				<Icon icon={ThumbsDown} size={18} />
				<span>{m.reply_bad()}</span>
			</button>
			<button
				type="button"
				class="mcs-tile"
				onclick={() => (onCopy(reply.message.content), close())}
			>
				<Icon icon={Copy} size={18} />
				<span>{m.reply_copy_short()}</span>
			</button>
			<button
				type="button"
				class="mcs-tile"
				onclick={() => (onShareReply(reply.message.id), close())}
			>
				<Icon icon={Share2} size={18} />
				<span>{m.reply_share_short()}</span>
			</button>
		</div>

		<div class="mcs-list">
			{#if reply.latest && !working}
				<button type="button" class="mcs-row" onclick={() => (sheet = { kind: 'regen', message: reply.message })}>
					<span class="mcs-row-ic"><Icon icon={RefreshCw} size={18} /></span>
					<span class="mcs-row-label">{m.reply_regenerate()}</span>
				</button>
				{#if otherModels.length}
					<button type="button" class="mcs-row" onclick={() => (sheet = { kind: 'regen', message: reply.message })}>
						<span class="mcs-row-ic"><Icon icon={Cpu} size={18} /></span>
						<span class="mcs-row-label">{m.reply_try_model()}</span>
						<span class="mcs-row-meta">{otherModels[0].label}</span>
						<span class="mcs-row-chev"><Icon icon={ChevronRight} size={16} /></span>
					</button>
				{/if}
				{#if reply.asked}
					{@const asked = reply.asked}
					<button type="button" class="mcs-row" onclick={() => (onEditMessage(asked.id), close())}>
						<span class="mcs-row-ic"><Icon icon={Pencil} size={18} /></span>
						<span class="mcs-row-label">{m.reply_edit_question()}</span>
					</button>
				{/if}
			{/if}
			{#if !(reply.latest && working)}
				<span class="mcs-divider" role="separator"></span>
				<button
					type="button"
					class="mcs-row mcs-row-danger"
					onclick={() => {
						const target = reply.message;
						close();
						onAskDeleteReply(target);
					}}
				>
					<span class="mcs-row-ic"><Icon icon={Trash2} size={18} /></span>
					<span class="mcs-row-label">{m.reply_delete()}</span>
				</button>
			{/if}
		</div>
	</Dialog>
{/if}

{#if sheet?.kind === 'regen'}
	{@const regen = sheet}
	<Dialog open title={m.reply_regenerate()} subtitle={m.regen_sheet_subtitle()} onclose={closed('regen')}>
		<div class="mcs-list">
			{#each [
				{ style: 'again', label: m.regen_again(), icon: RefreshCw },
				{ style: 'shorter', label: m.regen_shorter(), icon: Minimize2 },
				{ style: 'longer', label: m.regen_longer(), icon: Maximize2 },
				{ style: 'list', label: m.regen_list(), icon: List },
			] as const as option (option.style)}
				<button
					type="button"
					class="mcs-row"
					onclick={() => (onRegenerate(regen.message.id, option.style), close())}
				>
					<span class="mcs-row-ic"><Icon icon={option.icon} size={18} /></span>
					<span class="mcs-row-label">{option.label}</span>
				</button>
			{/each}

			{#if otherModels.length}
				<p class="mcs-group-head">{m.regen_models()}</p>
				{#each otherModels as option (option.key)}
					<button
						type="button"
						class="mcs-row"
						onclick={() => (onRegenerateWith(regen.message.id, option.key), close())}
					>
						<span class="mcs-row-ic">
							<Icon icon={option.source === m.models_nomi_credits() ? Sparkles : Cpu} size={18} />
						</span>
						<span class="mcs-row-label">{option.label}</span>
						<span class="mcs-row-meta">
							{option.source === m.models_nomi_credits() ? option.source : m.regen_source_key()}
						</span>
					</button>
				{/each}
			{/if}
		</div>
	</Dialog>
{/if}

{#if sheet?.kind === 'dislike'}
	{@const target = sheet.message}
	<Dialog open title={m.dislike_title()} subtitle={m.dislike_pick_any()} onclose={closed('dislike')}>
		<div class="mcs-dislike">
			<div role="group" aria-label={m.dislike_title()} class="mcs-chips">
				{#each REASONS as reason (reason.key)}
					{@const chosen = dislikeReasons.includes(reason.key)}
					<button
						type="button"
						class="mcs-chip"
						data-chosen={chosen ? 'true' : undefined}
						aria-pressed={chosen}
						onclick={() => toggleDislikeReason(reason.key)}
					>
						{#if chosen}<Icon icon={Check} size={13} />{/if}{reason.label()}
					</button>
				{/each}
			</div>
			<textarea
				bind:value={dislikeNote}
				rows="3"
				aria-label={m.dislike_note_label()}
				placeholder={m.dislike_note_placeholder()}
				class="mcs-textarea outline-none"
			></textarea>
			<div class="mcs-switch-row">
				<span class="mcs-switch-copy">
					<span class="mcs-switch-title">{m.dislike_include_chat()}</span>
					<span class="mcs-switch-sub">{m.dislike_include_chat_phone()}</span>
				</span>
				<button
					type="button"
					role="switch"
					aria-checked={dislikeIncludeChat}
					aria-label={m.dislike_include_chat()}
					class="mcs-switch"
					data-checked={dislikeIncludeChat ? 'true' : undefined}
					onclick={() => (dislikeIncludeChat = !dislikeIncludeChat)}
				>
					<span class="mcs-switch-thumb"></span>
				</button>
			</div>
			<Button
				variant="primary"
				onclick={() => {
					const message = target;
					const payload = {
						reasons: [...dislikeReasons],
						note: dislikeNote.trim(),
						includeChat: dislikeIncludeChat,
					};
					close();
					onDislike(message, payload);
				}}
			>
				{m.dislike_send()}
			</Button>
		</div>
	</Dialog>
{/if}

{#if sheet?.kind === 'mine'}
	{@const mine = sheet}
	<Dialog
		open
		title={m.mine_sheet_title()}
		subtitle={formatTime(mine.message.created_at)}
		onclose={closed('mine')}
	>
		<div class="mcs-lifted-wrap">
			<p class="mcs-lifted-bubble">{textOf(mine.message)}</p>
		</div>
		<div class="mcs-list">
			{#if mine.latest}
				<button type="button" class="mcs-row" onclick={() => (onEditMessage(mine.message.id), close())}>
					<span class="mcs-row-ic"><Icon icon={Pencil} size={18} /></span>
					<span class="mcs-row-label">{m.mine_edit()}</span>
				</button>
			{/if}
			<button type="button" class="mcs-row" onclick={() => (onCopy(mine.message.content), close())}>
				<span class="mcs-row-ic"><Icon icon={Copy} size={18} /></span>
				<span class="mcs-row-label">{m.mine_copy()}</span>
			</button>
			<button type="button" class="mcs-row" onclick={() => (onSelectText(mine.message.id), close())}>
				<span class="mcs-row-ic"><Icon icon={TextSelect} size={18} /></span>
				<span class="mcs-row-label">{m.mine_select()}</span>
			</button>
		</div>
	</Dialog>
{/if}

<Dialog open={sheet?.kind === 'tools'} title="Add to message" size="sm" onclose={closed('tools')}>
	<div class="mcs-list">
		{#if onAttach}
			<button
				type="button"
				class="mcs-row"
				onclick={() => {
					close();
					onAttach();
				}}
			>
				<span class="mcs-row-ic"><Icon icon={Paperclip} size={18} /></span>
				<span class="mcs-crew-copy">
					<span class="mcs-row-label">Attach file or photo</span>
					<span class="mcs-crew-role">PDF, spreadsheet, image, or doc</span>
				</span>
			</button>
		{/if}
		{#if models.length > 0}
			<button
				type="button"
				class="mcs-row"
				onclick={() => (sheet = { kind: 'model' })}
			>
				<span class="mcs-row-ic"><Icon icon={Cpu} size={18} /></span>
				<span class="mcs-crew-copy">
					<span class="mcs-row-label">Model & thinking</span>
					{#if modelLabel || thinking}
						<span class="mcs-crew-role">{[modelLabel, thinking?.label].filter(Boolean).join(' · ')}</span>
					{/if}
				</span>
				<span class="mcs-row-chev"><Icon icon={ChevronRight} size={16} /></span>
			</button>
		{/if}
		{#if crewOnly.length > 0}
			<button
				type="button"
				class="mcs-row"
				onclick={() => (sheet = { kind: 'crew' })}
			>
				<span class="mcs-row-ic"><Icon icon={AtSign} size={18} /></span>
				<span class="mcs-crew-copy">
					<span class="mcs-row-label">Bring crew (@)</span>
					<span class="mcs-crew-role">Mention another crew member in this chat</span>
				</span>
				<span class="mcs-row-chev"><Icon icon={ChevronRight} size={16} /></span>
			</button>
		{/if}
	</div>
</Dialog>

{#if sheet?.kind === 'model'}
	{@const retry = sheet.retry}
	<Dialog open title={m.composer_model_title()} onclose={closed('model')}>
		<div class="mcs-list">
			{#if thinking && onThinking && !retry}
				<p class="mcs-group-head">Thinking</p>
				<div class="mcs-think-row" role="radiogroup" aria-label="Thinking level">
					{#each thinking.levels as lvl (lvl.value)}
						<button
							type="button"
							role="radio"
							aria-checked={thinking.value === lvl.value}
							class="mcs-think-pill"
							data-active={thinking.value === lvl.value ? 'true' : undefined}
							onclick={() => onThinking(lvl.value)}
						>
							{lvl.label}
						</button>
					{/each}
				</div>
				<span class="mcs-divider" role="separator"></span>
			{/if}
			{#each models as group (group.group)}
				<p class="mcs-group-head">{group.group}</p>
				{#each group.models as option (option.key)}
					<button
						type="button"
						class="mcs-row"
						data-chosen={option.chosen ? 'true' : undefined}
						onclick={() => {
							const again = retry;
							close();
							onPickModel(option.key, option.source === m.models_nomi_credits(), again);
						}}
					>
						<span class="mcs-row-ic">
							<Icon
								icon={option.chosen ? Check : option.source === m.models_nomi_credits() ? Sparkles : Cpu}
								size={18}
							/>
						</span>
						<span class="mcs-row-label">{option.label}</span>
						<span class="mcs-row-meta">{option.source}</span>
					</button>
				{/each}
			{/each}
			{#if retry && creditsModel}
				{@const creditChoice = creditsModel}
				<div class="mcs-credit-cta">
					<Button
						variant="primary"
						onclick={() => {
							const again = retry;
							close();
							onPickModel(creditChoice.key, true, again);
						}}
					>
						{m.phone_action_credits_retry()}
					</Button>
				</div>
			{/if}
		</div>
	</Dialog>
{/if}

<Dialog open={sheet?.kind === 'crew'} title={m.composer_crew_title()} onclose={closed('crew')}>
	<div class="mcs-card">
		{#each crewOnly as option (option.name)}
			<button
				type="button"
				class="mcs-row"
				onclick={() => {
					close();
					onMentionCrew(option.name);
				}}
			>
				<span class="mcs-crew-av" aria-hidden="true">
					<Mascot agent={option.agent} shape={option.shape} tone={option.tone} size={32} live />
				</span>
				<span class="mcs-crew-copy">
					<span class="mcs-row-label">{option.name}</span>
					{#if option.role}
						<span class="mcs-crew-role">{option.role}</span>
					{/if}
				</span>
				<span class="mcs-crew-tag">@{option.name.toLowerCase().replace(/\s+/g, '')}</span>
			</button>
		{/each}
	</div>
</Dialog>

{#if sheet?.kind === 'group'}
	<Dialog
		open
		title={groupTitle || shownTitle}
		subtitle={`In this group · ${groupMembers.length}`}
		onclose={closed('group')}
	>
		<div class="mcs-list">
			<div class="mcs-card">
				{#each groupMembers as member, idx (idx)}
					<div class="mcs-member-row">
						<span class="mcs-crew-av" aria-hidden="true">
							<Mascot agent={member.agent} shape={member.shape} tone={member.tone} size={32} live />
						</span>
						<span class="mcs-crew-copy">
							<span class="mcs-row-label">{member.name}</span>
							{#if member.role}
								<span class="mcs-crew-role">{member.role}</span>
							{/if}
						</span>
					</div>
				{/each}
			</div>
			{#if addableCrew.length > 0}
				<p class="mcs-subhead">Add to group</p>
				<div class="mcs-card">
					{#each addableCrew as candidate (candidate.name)}
						<button
							type="button"
							class="mcs-row"
							onclick={() => {
								close();
								onMentionCrew(candidate.name);
							}}
						>
							<span class="mcs-crew-av" aria-hidden="true">
								<Mascot agent={candidate.agent} shape={candidate.shape} tone={candidate.tone} size={32} live />
							</span>
							<span class="mcs-crew-copy">
								<span class="mcs-row-label">{candidate.name}</span>
								{#if candidate.role}
									<span class="mcs-crew-role">{candidate.role}</span>
								{/if}
							</span>
							<span class="mcs-row-chev"><Icon icon={Plus} size={15} /></span>
						</button>
					{/each}
				</div>
			{/if}
		</div>
	</Dialog>
{/if}

<Dialog open={replyDelete !== null} title={m.delete_reply_title()} size="sm" onclose={onCancelDeleteReply}>
	<p class="mcs-confirm-body">{replyDelete?.body}</p>
	{#snippet footer()}
		<div class="mcs-confirm-actions">
			<Button variant="secondary" onclick={onCancelDeleteReply}>{m.action_cancel()}</Button>
			<Button
				variant="danger"
				onclick={() => {
					const target = replyDelete?.message;
					if (target) onConfirmDeleteReply(target);
				}}
			>
				{m.reply_delete()}
			</Button>
		</div>
	{/snippet}
</Dialog>

<Dialog bind:open={deleteOpen} title={m.chat_delete_title()} size="sm">
	<p class="mcs-confirm-body">{m.chat_delete_body_phone({ count: messageCount })}</p>
	{#snippet footer()}
		<div class="mcs-confirm-stack">
			<Button variant="secondary" onclick={onExportChat}>
				<Icon icon={Download} size={14} />
				<span>{m.chat_delete_export()}</span>
			</Button>
			<Button variant="danger" onclick={onConfirmDeleteChat}>
				<Icon icon={Trash2} size={14} />
				<span>{m.chat_delete()}</span>
			</Button>
			<Button variant="ghost" onclick={() => (deleteOpen = false)}>
				{m.action_cancel()}
			</Button>
		</div>
	{/snippet}
</Dialog>

{#if fileSheet}
	{@const failed = fileSheet}
	<Dialog open title={failed.name} subtitle={fileSheetDetail} onclose={() => (fileSheet = null)}>
		<div class="mcs-list">
			<button
				type="button"
				class="mcs-row"
				onclick={() => {
					const chip = failed;
					fileSheet = null;
					onRetryFile(chip);
				}}
			>
				<span class="mcs-row-ic"><Icon icon={RotateCw} size={18} /></span>
				<span class="mcs-crew-copy">
					<span class="mcs-row-label">{m.files_retry()}</span>
					<span class="mcs-crew-role">{m.files_sheet_retry_meta()}</span>
				</span>
			</button>
			<button
				type="button"
				class="mcs-row mcs-row-danger"
				onclick={() => {
					const chip = failed;
					fileSheet = null;
					onRemoveFile(chip);
				}}
			>
				<span class="mcs-row-ic"><Icon icon={X} size={18} /></span>
				<span class="mcs-crew-copy">
					<span class="mcs-row-label">{m.files_remove()}</span>
					<span class="mcs-crew-role">{m.files_sheet_remove_meta()}</span>
				</span>
			</button>
		</div>
	</Dialog>
{/if}

<style>
	.mcs-list {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.mcs-card {
		display: flex;
		flex-direction: column;
		border-radius: 16px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		overflow: hidden;
	}

	.mcs-row {
		display: flex;
		align-items: center;
		gap: 12px;
		width: 100%;
		min-height: 52px;
		padding: 10px 12px;
		border-radius: var(--nv-r-md);
		border: 0;
		background: transparent;
		color: var(--nv-text);
		text-align: start;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	.mcs-card .mcs-row {
		min-height: 58px;
		border-radius: 0;
	}

	.mcs-card .mcs-row + .mcs-row,
	.mcs-card .mcs-member-row + .mcs-member-row {
		border-top: 1px solid var(--nv-border);
	}

	.mcs-row:active {
		background: var(--nv-surface-2);
		transform: scale(0.99);
	}

	@media (hover: hover) and (pointer: fine) {
		.mcs-row:hover {
			background: var(--nv-surface-2);
		}
	}

	.mcs-row[data-chosen='true'] .mcs-row-ic {
		color: var(--nv-accent-text);
	}

	.mcs-row-danger {
		color: var(--nv-danger);
	}

	.mcs-row-danger .mcs-row-ic,
	.mcs-row-danger .mcs-row-label {
		color: var(--nv-danger);
	}

	.mcs-row-ic {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 22px;
		flex-shrink: 0;
		color: var(--nv-text-2);
	}

	.mcs-row-label {
		flex: 1;
		min-width: 0;
		font-size: 14.5px;
		font-weight: 600;
		line-height: 1.25;
		letter-spacing: -0.01em;
		color: var(--nv-text);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.mcs-row-meta {
		font-family: var(--nv-font-mono);
		font-size: 11.5px;
		color: var(--nv-text-3);
		flex-shrink: 0;
	}

	.mcs-row-chev {
		display: inline-flex;
		color: var(--nv-text-3);
		flex-shrink: 0;
	}

	.mcs-divider {
		height: 1px;
		margin: 6px 4px;
		background: var(--nv-border);
	}

	.mcs-group-head {
		margin: 8px 0 2px;
		padding: 0 12px;
		font-family: var(--nv-font-mono);
		font-size: 11px;
		font-weight: 600;
		letter-spacing: 0.04em;
		text-transform: uppercase;
		color: var(--nv-text-3);
	}

	.mcs-subhead {
		margin: 6px 0 2px;
		padding: 0 12px;
		font-size: 12px;
		font-weight: 600;
		color: var(--nv-text-3);
	}

	.mcs-think-row {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(0, 1fr));
		gap: 6px;
		padding: 6px 4px 4px;
	}

	.mcs-think-pill {
		min-height: 36px;
		padding: 0 8px;
		border-radius: 10px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 13px;
		font-weight: 500;
		cursor: pointer;
		touch-action: manipulation;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	.mcs-think-pill[data-active='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-weight: 600;
	}

	.mcs-form {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.mcs-form :global(.nv-btn) {
		width: 100%;
		min-height: 44px;
	}

	.mcs-label {
		font-size: 12.5px;
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.mcs-input {
		width: 100%;
		height: 44px;
		padding: 0 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: 16px;
		transition: border-color var(--nv-dur-fast) ease;
	}

	.mcs-input:focus {
		border-color: var(--nv-accent);
	}

	.mcs-tiles {
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		gap: 8px;
		margin-bottom: 6px;
	}

	.mcs-tile {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 6px;
		min-height: 64px;
		padding: 10px 6px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	.mcs-tile:active {
		background: var(--nv-surface-2);
		transform: scale(0.96);
	}

	.mcs-tile[data-active='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.mcs-dislike {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	.mcs-dislike :global(.nv-btn) {
		width: 100%;
		min-height: 44px;
	}

	.mcs-chips {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	.mcs-chip {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		min-height: 36px;
		padding: 0 14px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border-strong);
		background: transparent;
		color: var(--nv-text-2);
		font-size: 14px;
		font-weight: 500;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	.mcs-chip[data-chosen='true'] {
		border-color: var(--nv-text);
		background: var(--nv-text);
		color: var(--nv-bg);
	}

	.mcs-textarea {
		width: 100%;
		min-height: 84px;
		padding: 10px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-bg);
		color: var(--nv-text);
		font-family: inherit;
		font-size: 16px;
		line-height: 1.45;
		resize: none;
		transition: border-color var(--nv-dur-fast) ease;
	}

	.mcs-textarea::placeholder {
		color: var(--nv-text-3);
	}

	.mcs-textarea:focus {
		border-color: var(--nv-accent);
	}

	.mcs-switch-row {
		display: flex;
		align-items: center;
		gap: 12px;
	}

	.mcs-switch-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.mcs-switch-title {
		font-size: 14.5px;
		font-weight: 500;
		color: var(--nv-text);
	}

	.mcs-switch-sub {
		font-size: 12.5px;
		color: var(--nv-text-3);
	}

	.mcs-switch {
		position: relative;
		width: 44px;
		height: 26px;
		flex-shrink: 0;
		padding: 2px;
		border-radius: var(--nv-r-pill);
		border: 0;
		background: var(--nv-border-strong);
		cursor: pointer;
		touch-action: manipulation;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease;
	}

	.mcs-switch[data-checked='true'] {
		background: var(--nv-accent);
	}

	.mcs-switch-thumb {
		display: block;
		width: 22px;
		height: 22px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface);
		transform: translateX(0);
		transition: transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.mcs-switch[data-checked='true'] .mcs-switch-thumb {
		transform: translateX(18px);
	}

	.mcs-lifted-wrap {
		display: flex;
		justify-content: flex-end;
		padding-bottom: 4px;
	}

	.mcs-lifted-bubble {
		margin: 0;
		max-width: 100%;
		padding: 10px 14px;
		border-radius: 16px 16px 4px 16px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		color: var(--nv-text);
		font-size: 14.5px;
		line-height: 1.45;
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}

	.mcs-crew-av {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 38px;
		height: 38px;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		flex-shrink: 0;
		overflow: hidden;
	}

	.mcs-crew-av > :global(*) {
		transform: scale(0.78);
		transform-origin: center;
	}

	.mcs-crew-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.mcs-crew-role {
		font-size: 12.5px;
		line-height: 1.35;
		color: var(--nv-text-2);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.mcs-crew-tag {
		padding: 4px 8px;
		border-radius: 8px;
		background: var(--nv-surface-2);
		color: var(--nv-text-3);
		font-family: var(--nv-font-mono);
		font-size: 11.5px;
		font-weight: 500;
		line-height: 1.2;
		flex-shrink: 0;
	}

	.mcs-member-row {
		display: flex;
		align-items: center;
		gap: 12px;
		min-height: 58px;
		padding: 10px 12px;
	}

	.mcs-credit-cta {
		padding-top: 10px;
	}

	.mcs-credit-cta :global(.nv-btn) {
		width: 100%;
		min-height: 44px;
	}

	.mcs-confirm-body {
		margin: 0;
		font-size: 14px;
		line-height: 1.55;
		color: var(--nv-text-2);
	}

	.mcs-confirm-actions {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 8px;
		width: 100%;
	}

	.mcs-confirm-actions :global(.nv-btn) {
		width: 100%;
	}

	.mcs-confirm-stack {
		display: flex;
		flex-direction: column;
		gap: 8px;
		width: 100%;
	}

	.mcs-confirm-stack :global(.nv-btn) {
		width: 100%;
	}
</style>
