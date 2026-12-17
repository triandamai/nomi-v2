<script lang="ts">
	import { onMount } from 'svelte';
	import { AtSign, Check, ChevronRight, Cpu, Paperclip, Sparkles } from '@lucide/svelte';
	import { goto, invalidate } from '$app/navigation';
	import { page } from '$app/state';
	import { m } from '$lib/paraglide/messages';
	import type { ThinkingLevel } from '$lib/adapters/api';
	import { mentionOptions, modelMenu, phoneStarters, starters } from '$lib/adapters/chat';
	import { CREW, type CrewId } from '$lib/ds/agents/crew';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { chatHeader } from '$lib/chat/header.svelte';
	import { formatGroupName, getAgentDmSessionId, mentionedAgents, rememberAgentDm, rememberGroupChat } from '$lib/chat/dmThreads';
	import { startChat } from '$lib/chat/start';
	import { blockedReason, composeMessage, extensionOf, formatBytes, kindLabel, progressParts } from '$lib/chat/attachments';
	import { ComposerUploads, type Chip } from '$lib/chat/uploads.svelte';
	import AuraChatComposer, { type ComposerCrewOption } from '$lib/chat/AuraChatComposer.svelte';
	import MobileChatHeader from '$lib/chat/MobileChatHeader.svelte';
	import { toasts } from '$lib/toasts';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import FileChip from '$lib/ui/blocks/FileChip.svelte';
	import { phoneView } from '$lib/phone.svelte';
	import ChatTopBar from '../../ChatTopBar.svelte';
	import ChatWorkspaceShell from '../../ChatWorkspaceShell.svelte';
	import CustomAgentDialog, { type ManagedAgent } from '../../CustomAgentDialog.svelte';

	const CREW_STARTERS: Partial<Record<CrewId, string[]>> = {
		koda: [
			'Build a clean booking page for my business with QRIS',
			'Create a customer order tracker with status updates',
			'Help me fix a bug or polish an existing app',
		],
		dana: [
			"Summarize this week's spending and top categories",
			'Track unpaid supplier invoices due this week',
			'Set a monthly budget and flag overspending',
		],
		sora: [
			'Design a clean promo banner for my weekend launch',
			'Create a 5-slide pitch deck for my product',
			'Refresh my brand colors and typography hierarchy',
		],
		kala: [
			'Remind me to check supplier invoices every Friday at 9am',
			'Plan my focus blocks and meetings for tomorrow',
			'Set a gentle daily check-in reminder at 5pm',
		],
	};

	const VALID_CREW = new Set<string>(CREW.map((c) => c.id));
	const LETTERS = ['A', 'B', 'C', 'D'] as const;

	let { data } = $props();
	const guess = () => data.phone;
	const phone = phoneView(guess());

	const header = chatHeader();
	const startingDraft = () => data.draft ?? '';
	let draft = $state(startingDraft());
	let field: HTMLTextAreaElement | undefined = $state();
	let picker: HTMLInputElement | undefined = $state();
	let modelKey = $state<string | null>(null);
	let thinking = $state<ThinkingLevel>('medium');
	let busy = $state(false);
	let liveNote = $state('');
	let mobileSheet = $state<'tools' | 'model' | 'crew' | null>(null);

	const uploads = new ComposerUploads({
		announce: ({ kind, name }) => {
			liveNote = kind === 'uploaded' ? m.files_live_uploaded({ name }) : kind === 'failed' ? m.files_live_failed({ name }) : m.files_live_rejected({ name });
		},
		discard: (id) => void fetch(`/attachments/${id}`, { method: 'DELETE', keepalive: true }).catch(() => undefined),
	});

	const rawCrewParam = $derived(page.url.searchParams.get('crew'));
	const queryCrew = $derived.by<CrewId>(() =>
		rawCrewParam && VALID_CREW.has(rawCrewParam) ? (rawCrewParam as CrewId) : 'nomi',
	);
	const queryAgent = $derived(page.url.searchParams.get('agent')?.trim() || null);
	const explicitDmKey = $derived(queryAgent ? queryAgent : rawCrewParam && VALID_CREW.has(rawCrewParam) ? rawCrewParam : null);

	const crew = $derived(mentionOptions(data.crew.rows));
	const v4Crew = $derived<ComposerCrewOption[]>(
		crew.map((option) => {
			if (option.kind !== 'crew') return option;
			const match = data.crew.rows.find((row) => row.name.toLowerCase() === option.name.toLowerCase());
			return { ...option, shape: match?.shape, tone: match?.tone };
		}),
	);
	const crewOnly = $derived(
		v4Crew.filter((option): option is Extract<ComposerCrewOption, { kind: 'crew' }> => option.kind === 'crew'),
	);

	function mentionInComposer(name: string) {
		const tag = `@${name} `;
		if (!draft.toLowerCase().includes(`@${name.toLowerCase()}`)) {
			draft = draft.trim().length > 0 ? `${tag}${draft}` : tag;
		}
		requestAnimationFrame(() => {
			if (!field) return;
			field.focus();
			field.setSelectionRange(draft.length, draft.length);
		});
	}
	const customMember = $derived(queryAgent ? data.crew.rows.find((row) => row.name.toLowerCase() === queryAgent.toLowerCase()) : undefined);
	let manageOpen = $state(false);
	const managedAgent = $derived<ManagedAgent | null>(
		customMember?.isOwn && customMember.agentType
			? {
					agentType: customMember.agentType,
					name: customMember.name,
					role: customMember.role,
					look: customMember.look ?? 'koda',
					shape: customMember.shape,
					tone: customMember.tone,
				}
			: null,
	);

	let targetCrew = $state<CrewId>('nomi');
	$effect(() => {
		targetCrew = queryAgent ? (customMember?.look ?? 'koda') : queryCrew;
	});

	$effect(() => {
		if (!explicitDmKey) return;
		const valid = new Set(
			data.recents
				.filter((r) => r.kind === 'chat' && r.href.startsWith('/chat/'))
				.map((r) => r.href.slice('/chat/'.length)),
		);
		const existingId = getAgentDmSessionId(explicitDmKey, valid);
		if (existingId) {
			void goto(`/chat/${existingId}`, { replaceState: true });
		}
	});

	const activeMember = $derived(customMember ?? data.crew.rows.find((row) => row.agent === targetCrew));
	const activeName = $derived(queryAgent ?? activeMember?.name ?? CREW.find((c) => c.id === targetCrew)?.name ?? 'Nomi');
	const isDirectBot = $derived(Boolean(queryAgent) || targetCrew !== 'nomi');

	const models = $derived(modelMenu(data.models, modelKey ?? data.models.current?.key ?? null));
	const modelLabel = $derived(models.flatMap((group) => group.models).find((option) => option.chosen)?.label ?? data.models.current?.label);
	const LEVELS: Record<ThinkingLevel, () => string> = {
		low: m.thinking_low,
		medium: m.thinking_medium,
		high: m.thinking_high,
		max: m.thinking_max,
	};
	const thinkingChoice = $derived({
		label: LEVELS[thinking](),
		value: thinking,
		levels: (Object.keys(LEVELS) as ThinkingLevel[]).map((value) => ({ value, label: LEVELS[value]() })),
	});

	const options = $derived.by<{ label: string; prompt: string }[]>(() => {
		if (queryAgent) {
			const role = activeMember?.role?.trim();
			const first = role ? `Help me ${role.charAt(0).toLowerCase()}${role.slice(1)}` : `Start a task with ${activeName}`;
			return [
				{ label: first, prompt: `@${activeName} ${first}` },
				{ label: `Review what’s waiting on me today`, prompt: `@${activeName} Review what’s waiting on me today` },
				{ label: `Suggest a quick plan we can run right now`, prompt: `@${activeName} Suggest a quick plan we can run right now` },
			];
		}
		if (targetCrew !== 'nomi' && CREW_STARTERS[targetCrew]) {
			return CREW_STARTERS[targetCrew]!.map((label) => ({
				label,
				prompt: `@${activeName} ${label}`,
			}));
		}
		const all = phone.current ? phoneStarters(data.crew.rows) : starters(data.crew.rows);
		const nomiFirst = [...all.filter((item) => item.agent === 'nomi'), ...all.filter((item) => item.agent !== 'nomi')];
		return nomiFirst.slice(0, 3).map((item) => ({ label: item.label, prompt: item.text }));
	});

	const blocked = $derived.by<string | true | undefined>(() => {
		const reason = blockedReason(uploads.chips);
		if (!reason) return undefined;
		if (reason.kind === 'uploading') return true;
		if (reason.kind === 'rejected') return m.files_hint_rejected({ name: reason.name });
		if (reason.kind === 'failed') return reason.count === 1 ? m.files_hint_failed_one() : m.files_hint_failed_many({ count: String(reason.count) });
		return undefined;
	});

	function fileDetail(chip: Chip): string {
		if (chip.status === 'uploading') {
			const progress = m.files_progress(progressParts(chip.progress ?? 0, chip.size));
			return chip.again ? m.files_again({ progress }) : progress;
		}
		if (chip.status === 'failed') return "Couldn't upload. Tap retry.";
		if (chip.status === 'rejected') return extensionOf(chip.name) ? m.files_rejected({ ext: extensionOf(chip.name) }) : m.files_rejected_plain();
		return `${kindLabel({ name: chip.name, kind: chip.uploaded?.kind ?? '' })} · ${formatBytes(chip.size)}`;
	}

	function pickFiles(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		if (input.files?.length) uploads.add(Array.from(input.files));
		input.value = '';
	}

	async function start(text: string) {
		if (busy) return;
		busy = true;
		const payload = composeMessage(text, uploads.uploaded.map((file) => file.reference));
		const crewLookup = crew
			.filter((c): c is Extract<(typeof crew)[number], { kind: 'crew' }> => c.kind === 'crew')
			.map((c) => ({ agent: c.agent, name: c.name }));
		const mentioned = mentionedAgents(text, crewLookup);
		const combined: { agent: CrewId; name: string }[] = [];
		const seenNames = new Set<string>();
		const addAgent = (item: { agent: CrewId; name: string }) => {
			const key = item.name.trim().toLowerCase();
			if (!key || seenNames.has(key)) return;
			seenNames.add(key);
			combined.push(item);
		};
		if (explicitDmKey) {
			addAgent({ agent: targetCrew, name: activeName });
		}
		for (const item of mentioned) addAgent(item);

		const started = await startChat(payload, { model: modelKey, thinking });
		busy = false;
		if (started.kind === 'opened') {
			uploads.clear();
			const sessionId = started.href.startsWith('/chat/') ? started.href.slice('/chat/'.length) : '';
			if (sessionId && combined.length >= 2) {
				rememberGroupChat(
					sessionId,
					combined.map((a) => a.agent),
					formatGroupName(combined.map((a) => a.name)),
					combined.map((a) => a.name),
					true,
				);
				await invalidate('app:shell');
			} else if (explicitDmKey && sessionId) {
				rememberAgentDm(explicitDmKey, sessionId);
				await invalidate('app:shell');
			}
			return void goto(started.href, { replaceState: true });
		}
		draft = text;
		if (started.kind === 'offline') toasts.show({ kind: 'error', title: m.home_start_failed(), detail: m.home_start_offline() });
		else if (started.kind === 'signed_out') header.signedOutDraft = text;
		else toasts.show({ kind: 'error', title: m.home_start_failed() });
	}

	onMount(() => {
		if (!matchMedia('(pointer: coarse)').matches) field?.focus();
	});
</script>

<svelte:head><title>{!isDirectBot ? m.nav_new_chat() : activeName} · {m.app_name()}</title></svelte:head>

<input bind:this={picker} type="file" multiple hidden onchange={pickFiles} />
<span class="sr-only" aria-live="polite">{liveNote}</span>

<ChatWorkspaceShell
	theme={data.theme}
	personName={data.person.name}
	recents={data.recents}
	unread={data.unread}
	usage={data.usage}
	crew={data.crew.rows}
	streaming={busy}
	showBottomBar={false}
>
	{#snippet topbar()}
		{#if !phone.current}
			<ChatTopBar
				agent={targetCrew}
				shape={customMember?.shape}
				tone={customMember?.tone}
				label={activeName}
				working={busy}
				customAgent={Boolean(managedAgent)}
				onManageAgent={managedAgent ? () => (manageOpen = true) : undefined}
			/>
		{/if}
	{/snippet}

	<div class="nc-stage">
		{#if phone.current}
			<MobileChatHeader
				title={activeName}
				subtitle={activeMember?.role || 'New chat'}
				who={{
					agent: targetCrew,
					shape: customMember?.shape,
					tone: customMember?.tone,
					name: activeName,
				}}
				working={busy}
				onback={() => void goto('/chats')}
				onManageCrew={managedAgent ? () => (manageOpen = true) : undefined}
			/>
		{/if}
		<div class="nc-scroll" data-nv-scroll>
			<div class="nc-thread-bottom">
				<div class="nc-welcome-row">
					<span class="nc-welcome-mascot">
						<Mascot agent={targetCrew} shape={customMember?.shape} tone={customMember?.tone} size={32} live mood={busy ? 'thinking' : 'idle'} />
					</span>

					<div class="nc-welcome-card">
						{#if phone.current}
							<h2 class="nc-greet">
								{!isDirectBot ? m.chat_blank_title() : `Hi, I’m ${activeName}. Good to meet you.`}
							</h2>
						{:else}
							<h1 class="nc-greet">
								{!isDirectBot ? m.chat_blank_title() : `Hi, I’m ${activeName}. Good to meet you.`}
							</h1>
						{/if}

						<div class="nc-prompt-box">
							<p class="nc-prompt-title">What should I start on?</p>
							<div class="nc-options">
								{#each options as opt, idx (opt.label)}
									<button
										type="button"
										class="nc-opt-row"
										onclick={() => void start(opt.prompt)}
									>
										<span class="nc-opt-key">{LETTERS[idx]}</span>
										<span class="nc-opt-text">{opt.label}</span>
									</button>
								{/each}
								<button
									type="button"
									class="nc-opt-row nc-opt-muted"
									onclick={() => field?.focus()}
								>
									<span class="nc-opt-key">{LETTERS[options.length] ?? 'D'}</span>
									<span class="nc-opt-text">Something else</span>
								</button>
							</div>
						</div>
					</div>
				</div>
			</div>
		</div>

		<div class="nc-dock">
			<div class="nc-dock-inner">
				{#snippet attachedFiles()}
					{#if uploads.chips.length > 0}
						<div class="nc-chips">
							{#each uploads.chips as chip (chip.key)}
								<FileChip
									name={chip.name}
									status={chip.status}
									detail={fileDetail(chip)}
									progress={chip.progress}
									removeLabel={m.files_remove()}
									retryLabel={m.files_retry()}
									onremove={() => uploads.remove(chip.key)}
									onretry={() => uploads.retry(chip.key)}
								/>
							{/each}
						</div>
					{/if}
				{/snippet}
				<AuraChatComposer
					phone={phone.current}
					bind:value={draft}
					bind:field
					bind:targetCrew
					targetAgentName={queryAgent ?? undefined}
					placeholder={`Ask ${activeName}…`}
					{busy}
					pickerAbove
					crew={v4Crew}
					model={modelLabel}
					{models}
					thinking={thinkingChoice}
					attached={uploads.uploaded.length > 0}
					{blocked}
					files={uploads.chips.length > 0 ? attachedFiles : undefined}
					onattach={() => picker?.click()}
					onOpenToolsSheet={phone.current ? () => (mobileSheet = 'tools') : undefined}
					onsend={(text) => void start(text)}
					onmodel={(key) => (modelKey = key)}
					onthinking={(level) => (thinking = level as ThinkingLevel)}
				/>
			</div>
		</div>
	</div>

	{#if phone.current}
		<Dialog open={mobileSheet === 'tools'} title="Add to message" size="sm" onclose={() => (mobileSheet = null)}>
			<div class="nc-sheet-list">
				<button
					type="button"
					class="nc-sheet-row"
					onclick={() => {
						mobileSheet = null;
						picker?.click();
					}}
				>
					<span class="nc-sheet-ic"><Icon icon={Paperclip} size={18} /></span>
					<span class="nc-sheet-copy">
						<span class="nc-sheet-label">Attach file or photo</span>
						<span class="nc-sheet-sub">PDF, spreadsheet, image, or doc</span>
					</span>
				</button>
				{#if models.length > 0}
					<button
						type="button"
						class="nc-sheet-row"
						onclick={() => (mobileSheet = 'model')}
					>
						<span class="nc-sheet-ic"><Icon icon={Cpu} size={18} /></span>
						<span class="nc-sheet-copy">
							<span class="nc-sheet-label">Model & thinking</span>
							<span class="nc-sheet-sub">{[modelLabel, thinkingChoice.label].filter(Boolean).join(' · ')}</span>
						</span>
						<span class="nc-sheet-chev"><Icon icon={ChevronRight} size={16} /></span>
					</button>
				{/if}
				{#if crewOnly.length > 0}
					<button
						type="button"
						class="nc-sheet-row"
						onclick={() => (mobileSheet = 'crew')}
					>
						<span class="nc-sheet-ic"><Icon icon={AtSign} size={18} /></span>
						<span class="nc-sheet-copy">
							<span class="nc-sheet-label">Bring crew (@)</span>
							<span class="nc-sheet-sub">Mention crew to start a group chat</span>
						</span>
						<span class="nc-sheet-chev"><Icon icon={ChevronRight} size={16} /></span>
					</button>
				{/if}
			</div>
		</Dialog>

		<Dialog open={mobileSheet === 'model'} title={m.composer_model_title()} onclose={() => (mobileSheet = null)}>
			<div class="nc-sheet-list">
				<p class="nc-sheet-head">Thinking</p>
				<div class="nc-think-row" role="radiogroup" aria-label="Thinking level">
					{#each thinkingChoice.levels as lvl (lvl.value)}
						<button
							type="button"
							role="radio"
							aria-checked={thinkingChoice.value === lvl.value}
							class="nc-think-pill"
							data-active={thinkingChoice.value === lvl.value ? 'true' : undefined}
							onclick={() => (thinking = lvl.value as ThinkingLevel)}
						>
							{lvl.label}
						</button>
					{/each}
				</div>
				<span class="nc-sheet-div" role="separator"></span>
				{#each models as group (group.group)}
					<p class="nc-sheet-head">{group.group}</p>
					{#each group.models as option (option.key)}
						<button
							type="button"
							class="nc-sheet-row"
							data-chosen={option.chosen ? 'true' : undefined}
							onclick={() => {
								modelKey = option.key;
								mobileSheet = null;
							}}
						>
							<span class="nc-sheet-ic">
								<Icon icon={option.chosen ? Check : option.source === m.models_nomi_credits() ? Sparkles : Cpu} size={18} />
							</span>
							<span class="nc-sheet-label">{option.label}</span>
							<span class="nc-sheet-meta">{option.source}</span>
						</button>
					{/each}
				{/each}
			</div>
		</Dialog>

		<Dialog open={mobileSheet === 'crew'} title={m.composer_crew_title()} onclose={() => (mobileSheet = null)}>
			<div class="nc-sheet-card">
				{#each crewOnly as option (option.name)}
					<button
						type="button"
						class="nc-sheet-row"
						onclick={() => {
							const chosen = option.name;
							mobileSheet = null;
							mentionInComposer(chosen);
						}}
					>
						<span class="nc-sheet-av" aria-hidden="true">
							<Mascot agent={option.agent} shape={option.shape} tone={option.tone} size={32} live />
						</span>
						<span class="nc-sheet-copy">
							<span class="nc-sheet-label">{option.name}</span>
							{#if option.role}
								<span class="nc-sheet-sub">{option.role}</span>
							{/if}
						</span>
						<span class="nc-sheet-tag">@{option.name.toLowerCase().replace(/\s+/g, '')}</span>
					</button>
				{/each}
			</div>
		</Dialog>
	{/if}
	<CustomAgentDialog bind:open={manageOpen} agent={managedAgent} onclose={() => (manageOpen = false)} />
</ChatWorkspaceShell>

<style>
	.nc-stage {
		position: relative;
		display: flex;
		flex-direction: column;
		min-height: 0;
		flex: 1;
	}

	.nc-scroll {
		flex: 1;
		min-height: 0;
		overflow-y: auto;
		display: flex;
		flex-direction: column;
		justify-content: flex-end;
		padding: 24px 20px 14px;
	}

	.nc-thread-bottom {
		width: 100%;
		max-width: 720px;
		margin: 0 auto;
	}

	.nc-welcome-row {
		display: flex;
		align-items: flex-end;
		gap: 10px;
		max-width: 520px;
	}

	.nc-welcome-mascot {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		margin-bottom: 4px;
	}

	.nc-welcome-card {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 16px;
		border-radius: 20px 20px 20px 6px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-shadow-sm);
	}

	.nc-greet {
		margin: 0;
		font-size: 15px;
		font-weight: 500;
		line-height: 1.45;
		color: var(--nv-text);
	}

	.nc-prompt-box {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 14px;
		border-radius: 14px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.nc-prompt-title {
		margin: 0 0 2px;
		font-size: 14px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.nc-options {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.nc-opt-row {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		padding: 7px 8px;
		border-radius: 10px;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 14px;
		line-height: 1.4;
		text-align: left;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.nc-opt-row:hover {
		background: var(--nv-surface-2);
	}

	.nc-opt-muted {
		color: var(--nv-text-3);
	}

	.nc-opt-muted:hover {
		color: var(--nv-text-2);
	}

	.nc-opt-key {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 22px;
		height: 22px;
		border-radius: 6px;
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 11px;
		font-weight: 600;
		flex-shrink: 0;
	}

	.nc-opt-text {
		min-width: 0;
		flex: 1;
	}

	.nc-dock {
		flex-shrink: 0;
		padding: 0 48px 24px;
	}

	.nc-dock-inner {
		width: 100%;
		max-width: 720px;
		margin: 0 auto;
	}

	.nc-chips {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	@media (max-width: 1023px) {
		.nc-dock {
			padding: 0 16px calc(16px + env(safe-area-inset-bottom));
		}
	}

	@media (max-width: 767px) {
		.nc-scroll {
			padding: calc(76px + env(safe-area-inset-top, 0px)) 14px 12px;
		}

		.nc-dock {
			padding: 0;
		}

		.nc-welcome-card {
			padding: 14px;
		}
	}

	.nc-sheet-list {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.nc-sheet-card {
		display: flex;
		flex-direction: column;
		border-radius: 16px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		overflow: hidden;
	}

	.nc-sheet-row {
		display: flex;
		align-items: center;
		gap: 12px;
		width: 100%;
		min-height: 54px;
		padding: 10px 12px;
		border-radius: var(--nv-r-md);
		border: 0;
		background: transparent;
		color: var(--nv-text);
		text-align: start;
		cursor: pointer;
		touch-action: manipulation;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease;
	}

	.nc-sheet-card .nc-sheet-row {
		min-height: 58px;
		border-radius: 0;
	}

	.nc-sheet-card .nc-sheet-row + .nc-sheet-row {
		border-top: 1px solid var(--nv-border);
	}

	.nc-sheet-row:active {
		background: var(--nv-surface-2);
	}

	.nc-sheet-row[data-chosen='true'] .nc-sheet-ic {
		color: var(--nv-accent-text);
	}

	.nc-sheet-av {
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

	.nc-sheet-av > :global(*) {
		transform: scale(0.78);
		transform-origin: center;
	}

	.nc-sheet-ic {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 34px;
		height: 34px;
		border-radius: 10px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		flex-shrink: 0;
		color: var(--nv-text-2);
	}

	.nc-sheet-copy {
		display: flex;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
		flex: 1;
	}

	.nc-sheet-label {
		font-size: 14.5px;
		font-weight: 600;
		line-height: 1.25;
		letter-spacing: -0.01em;
		color: var(--nv-text);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.nc-sheet-sub {
		font-size: 12.5px;
		line-height: 1.35;
		color: var(--nv-text-2);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.nc-sheet-tag {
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

	.nc-sheet-meta {
		font-family: var(--nv-font-mono);
		font-size: 11.5px;
		color: var(--nv-text-3);
		flex-shrink: 0;
	}

	.nc-sheet-chev {
		display: inline-flex;
		color: var(--nv-text-3);
		flex-shrink: 0;
	}

	.nc-sheet-head {
		margin: 8px 0 2px;
		padding: 0 12px;
		font-family: var(--nv-font-mono);
		font-size: 11px;
		font-weight: 600;
		letter-spacing: 0.04em;
		text-transform: uppercase;
		color: var(--nv-text-3);
	}

	.nc-sheet-div {
		height: 1px;
		margin: 6px 4px;
		background: var(--nv-border);
	}

	.nc-think-row {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(0, 1fr));
		gap: 6px;
		padding: 6px 4px 4px;
	}

	.nc-think-pill {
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

	.nc-think-pill[data-active='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-weight: 600;
	}
</style>
