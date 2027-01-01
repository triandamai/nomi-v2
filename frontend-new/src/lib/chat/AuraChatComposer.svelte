<script lang="ts" module>
	export type ComposerModelGroup = {
		group: string;
		models: { key: string; label: string; source: string; chosen: boolean }[];
	};

	export type ComposerThinking = {
		label: string;
		value: string;
		levels: { value: string; label: string }[];
	};

	export type ComposerCrewOption =
		| {
				kind: 'crew';
				agent: import('$lib/ds/agents/crew').CrewId;
				shape?: import('$lib/ds/agents/shapes').AgentShapeName;
				tone?: import('$lib/ds/agents/shapes').AgentTone;
				name: string;
				role: string;
		  }
		| { kind: 'file'; name: string; where: string };
</script>

<script lang="ts">
	import type { Snippet } from 'svelte';
	import { ArrowUp, AtSign, ChevronDown, Cpu, FilePenLine, ListChecks, Mic, Plus, Square } from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { m } from '$lib/paraglide/messages';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { VoiceDictation } from '$lib/chat/voice.svelte';
	import type { BuildMode, SendWhen } from '$lib/adapters/build';
	import BuildModePicker from '$lib/ui/blocks/BuildModePicker.svelte';
	import ChoiceMenu from '$lib/ui/blocks/ChoiceMenu.svelte';
	import ModelPicker, { type ModelOption as PickerModelOption, type ThinkingLevel as PickerThinkingLevel } from '$lib/ui/blocks/ModelPicker.svelte';

	type Props = {
		value?: string;
		placeholder?: string;
		busy?: boolean;
		whileBusy?: 'block' | 'choose';
		mode?: { value: BuildMode; onchange: (mode: BuildMode) => void };
		phone?: boolean;
		layout?: 'pill' | 'stacked';
		noticeText?: string;
		targetCrew?: CrewId;
		targetAgentName?: string;
		crew?: ComposerCrewOption[];
		model?: string;
		models?: ComposerModelGroup[];
		thinking?: ComposerThinking;
		enterSends?: boolean;
		pickerAbove?: boolean;
		field?: HTMLTextAreaElement;
		onsend: (text: string, when?: SendWhen) => void;
		onstop?: () => void;
		onattach?: () => void;
		onrecord?: () => void;
		onmodel?: (key: string) => void;
		onthinking?: (level: string) => void;
		onOpenToolsSheet?: () => void;
		onOpenModelSheet?: () => void;
		onOpenCrewSheet?: () => void;
		onSummonCrew?: (option: { agent: CrewId; name: string }) => void;
		files?: Snippet;
		notice?: Snippet;
		attached?: boolean;
		blocked?: string | true;
		describedBy?: string;
		top?: Snippet;
		action?: Snippet;
		answering?: { ready: boolean; label: string };
	};

	let {
		value = $bindable(''),
		placeholder,
		busy = false,
		whileBusy = 'block',
		mode,
		phone = false,
		layout = 'pill',
		noticeText,
		targetCrew = $bindable<CrewId>('nomi'),
		targetAgentName,
		crew = [],
		model,
		models = [],
		thinking,
		enterSends = true,
		pickerAbove = true,
		field = $bindable(),
		onsend,
		onstop,
		onattach,
		onrecord,
		onmodel,
		onthinking,
		onOpenToolsSheet,
		onOpenModelSheet,
		onOpenCrewSheet: _onOpenCrewSheet,
		onSummonCrew,
		files,
		notice,
		attached = false,
		blocked,
		describedBy,
		top,
		action,
		answering,
	}: Props = $props();

	const id = $props.id();
	const canSend = $derived((answering ? answering.ready : value.trim().length > 0 || attached) && !blocked);
	const hintId = $derived(typeof blocked === 'string' ? `${id}-blocked` : describedBy);

	const HIDDEN_SUMMON = new Set<CrewId>(['personality', 'supervisor']);
	const crewOnly = $derived(
		crew.filter(
			(option): option is Extract<ComposerCrewOption, { kind: 'crew' }> =>
				option.kind === 'crew' && !HIDDEN_SUMMON.has(option.agent),
		),
	);

	const activeCrewName = $derived(targetAgentName?.trim() || crewOnly.find((c) => c.agent === targetCrew)?.name || 'Nomi');
	const effectivePlaceholder = $derived(placeholder ?? `Message ${activeCrewName}…`);
	const hasModelPicker = $derived(Boolean(model && models.length > 0 && (onmodel || onOpenModelSheet)));

	const pickerModels = $derived<PickerModelOption[]>(
		models.flatMap((group) => {
			const isByok = group.group === m.models_your_keys();
			return group.models.map((opt) => ({
				id: opt.key,
				label: opt.label,
				provider: opt.source || group.group,
				badge: '',
				note: '',
				group: isByok ? ('byok' as const) : ('nomi' as const),
			}));
		}),
	);

	const selectedPickerModel = $derived(
		models.flatMap((g) => g.models).find((o) => o.chosen)?.key ?? pickerModels[0]?.id ?? '',
	);
	const currentModelLabel = $derived(
		pickerModels.find((o) => o.id === selectedPickerModel)?.label ?? model ?? pickerModels[0]?.label ?? '',
	);

	const selectedPickerThinking = $derived.by<PickerThinkingLevel>(() => {
		const raw = thinking?.value?.toLowerCase();
		if (raw === 'low') return 'Low';
		if (raw === 'high' || raw === 'max') return 'High';
		return 'Medium';
	});

	let summonOpen = $state(false);
	let summonAnchor = $state<HTMLDivElement>();
	const voice = new VoiceDictation();
	const listening = $derived(voice.listening);
	let mention = $state<{ start: number; query: string } | null>(null);
	let active = $state(0);
	let multiline = $state(false);
	let focused = $state(false);

	$effect(() => {
		if (!summonOpen) return;
		const onDown = (event: PointerEvent) => {
			if (summonAnchor && !summonAnchor.contains(event.target as Node)) {
				summonOpen = false;
			}
		};
		document.addEventListener('pointerdown', onDown, true);
		return () => {
			document.removeEventListener('pointerdown', onDown, true);
		};
	});

	const mentionOptions = $derived(
		mention
			? crewOnly.filter((option) => option.name.toLowerCase().startsWith(mention!.query.toLowerCase()))
			: [],
	);
	const picking = $derived(mentionOptions.length > 0);
	const phoneIdle = $derived(phone && !focused && !value.trim() && !attached && !files && !notice && !noticeText && !picking);

	function closeMenus() {
		summonOpen = false;
	}

	let summonTriggerEl = $state<HTMLButtonElement>();

	function handleSummonMenuKeydown(event: KeyboardEvent) {
		const menu = event.currentTarget as HTMLElement | null;
		const items = menu ? Array.from(menu.querySelectorAll<HTMLButtonElement>('[role="menuitem"]')) : [];
		if (event.key === 'Escape') {
			event.preventDefault();
			summonOpen = false;
			summonTriggerEl?.focus();
			return;
		}
		if (items.length === 0) return;
		const currentIdx = items.indexOf(document.activeElement as HTMLButtonElement);
		if (event.key === 'ArrowDown') {
			event.preventDefault();
			items[(currentIdx + 1) % items.length]?.focus();
		} else if (event.key === 'ArrowUp') {
			event.preventDefault();
			items[(currentIdx - 1 + items.length) % items.length]?.focus();
		} else if (event.key === 'Home') {
			event.preventDefault();
			items[0]?.focus();
		} else if (event.key === 'End') {
			event.preventDefault();
			items[items.length - 1]?.focus();
		}
	}

	$effect(() => {
		if (!summonOpen || !summonAnchor) return;
		const anchor = summonAnchor;
		requestAnimationFrame(() => {
			anchor.querySelector<HTMLButtonElement>('[role="menuitem"]')?.focus();
		});
	});

	function findMention() {
		if (!field) return;
		const before = value.slice(0, field.selectionStart ?? value.length);
		const match = /(^|\s)@(\w*)$/.exec(before);
		mention = match ? { start: before.length - match[2].length - 1, query: match[2] } : null;
		active = 0;
	}

	function pickMention(option: Extract<ComposerCrewOption, { kind: 'crew' }>) {
		if (!mention || !field) return;
		const caret = field.selectionStart ?? value.length;
		const inserted = `@${option.name} `;
		value = value.slice(0, mention.start) + inserted + value.slice(caret);
		const at = mention.start + inserted.length;
		mention = null;
		onSummonCrew?.({ agent: option.agent, name: option.name });
		requestAnimationFrame(() => field?.setSelectionRange(at, at));
	}

	function summonAgent(option: Extract<ComposerCrewOption, { kind: 'crew' }>) {
		summonOpen = false;
		const tag = `@${option.name} `;
		if (!value.toLowerCase().includes(`@${option.name.toLowerCase()}`)) {
			value = value.trim().length > 0 ? `${tag}${value}` : tag;
		}
		onSummonCrew?.({ agent: option.agent, name: option.name });
		requestAnimationFrame(() => {
			if (!field) return;
			field.focus();
			field.setSelectionRange(value.length, value.length);
		});
	}

	$effect(() => () => voice.abort());

	function toggleVoice() {
		if (onrecord) {
			onrecord();
			return;
		}
		voice.toggle(value, (nextDraft) => {
			value = nextDraft;
			if (!window.matchMedia('(pointer: coarse)').matches) {
				requestAnimationFrame(() => field?.focus());
			}
		});
	}

	const apple = typeof navigator !== 'undefined' && /mac|iphone|ipad/i.test(navigator.userAgent);
	const nextKeys = $derived(enterSends ? 'Enter' : apple ? '⌘ Enter' : 'Ctrl Enter');
	const afterKeys = apple ? '⌥ Enter' : 'Alt Enter';
	const SETTLE_MS = 500;
	let sentAt = -Infinity;

	const planning = $derived(mode?.value === 'plan');
	const joining = $derived(busy && whileBusy === 'choose' && !answering);
	const choosing = $derived(joining && !planning);

	function send(when: SendWhen = 'next') {
		if (!canSend) return;
		voice.stop();
		const raw = value.trim();
		if (answering) {
			mention = null;
			closeMenus();
			onsend(raw);
			return;
		}
		const needsPrefix = Boolean(raw && !/^@\w+/i.test(raw) && (targetAgentName?.trim() || targetCrew !== 'nomi'));
		const text = needsPrefix ? `@${activeCrewName} ${raw}` : raw;
		onsend(text, choosing ? when : joining ? 'after' : undefined);
		value = '';
		mention = null;
		closeMenus();
		sentAt = performance.now();
	}

	function stopClicked(event: MouseEvent) {
		if (event.detail > 1 || performance.now() - sentAt < SETTLE_MS) return;
		onstop?.();
	}

	function onkeydown(event: KeyboardEvent) {
		if (picking) {
			if (event.key === 'ArrowDown') {
				event.preventDefault();
				active = (active + 1) % mentionOptions.length;
				return;
			}
			if (event.key === 'ArrowUp') {
				event.preventDefault();
				active = (active - 1 + mentionOptions.length) % mentionOptions.length;
				return;
			}
			if (event.key === 'Home') {
				event.preventDefault();
				active = 0;
				return;
			}
			if (event.key === 'End') {
				event.preventDefault();
				active = mentionOptions.length - 1;
				return;
			}
			if (event.key === 'Enter' || event.key === 'Tab') {
				event.preventDefault();
				pickMention(mentionOptions[active]);
				return;
			}
			if (event.key === 'Escape') {
				event.preventDefault();
				event.stopPropagation();
				mention = null;
				return;
			}
		}
		if (event.key === 'Escape' && summonOpen) {
			event.preventDefault();
			closeMenus();
			return;
		}
		if (event.key !== 'Enter' || event.shiftKey || event.isComposing) return;
		if (!enterSends && !event.metaKey && !event.ctrlKey && !(choosing && event.altKey)) return;
		event.preventDefault();
		send(event.altKey ? 'after' : 'next');
	}

	function grow(element: HTMLTextAreaElement) {
		$effect(() => {
			if (!value) {
				element.style.height = layout === 'stacked' ? 'auto' : '36px';
				multiline = false;
				return;
			}
			element.style.height = 'auto';
			const next = Math.min(element.scrollHeight, 180);
			element.style.height = `${next}px`;
			multiline = next > 38 || value.includes('\n');
		});
	}
</script>

{#snippet attachBtn()}
	{#if phone && onOpenToolsSheet}
		<button
			type="button"
			class="ac-icon-btn"
			aria-label="Add file, model, or crew"
			title="Add file, model, or crew"
			onclick={onOpenToolsSheet}
		>
			<Icon icon={Plus} size={layout === 'stacked' ? 16 : 18} />
		</button>
	{:else if onattach}
		<button
			type="button"
			class="ac-icon-btn"
			aria-label={m.composer_attach()}
			title={m.composer_attach()}
			onclick={onattach}
		>
			<Icon icon={Plus} size={layout === 'stacked' ? 16 : 18} />
		</button>
	{/if}
{/snippet}

{#snippet promptField()}
	<textarea
		bind:this={field}
		bind:value
		placeholder={effectivePlaceholder}
		aria-label={answering ? m.clarify_your_answer() : m.composer_field()}
		aria-autocomplete="list"
		aria-controls={picking ? `${id}-mentions` : undefined}
		aria-activedescendant={picking ? `${id}-mentions-option-${active}` : undefined}
		rows={layout === 'stacked' && !answering ? 2 : 1}
		enterkeyhint="send"
		{onkeydown}
		oninput={findMention}
		onclick={findMention}
		onfocus={() => (focused = true)}
		onblur={() => {
			focused = false;
			setTimeout(() => (mention = null), 120);
		}}
		use:grow
		class="ac-input outline-none"
	></textarea>
{/snippet}

{#snippet modeSlot()}
	{#if mode && !answering}<BuildModePicker value={mode.value} onchange={mode.onchange} />{/if}
{/snippet}

{#snippet modelPickerSlot()}
	{#if hasModelPicker}
		{#if phone && layout === 'stacked'}
			{#if onOpenModelSheet}
				<button
					type="button"
					class="ac-model-pill"
					aria-label={currentModelLabel || m.models_tip()}
					onclick={onOpenModelSheet}
				>
					<Icon icon={Cpu} size={13} />
					<span class="ac-model-pill-name">{currentModelLabel}</span>
					<Icon icon={ChevronDown} size={12} />
				</button>
			{:else}
				<div class="ac-picker-wrap">
					<ModelPicker
						models={pickerModels}
						bind:selectedModel={() => selectedPickerModel, () => {}}
						bind:selectedThinking={() => selectedPickerThinking, () => {}}
						align="start"
						onSelectModel={(key) => onmodel?.(key)}
						onSelectThinking={(lvl) => onthinking?.(lvl.toLowerCase())}
						onManageKeys={() => void goto('/settings/models')}
					/>
				</div>
			{/if}
		{:else if !phone}
			<div class="ac-picker-wrap">
				<ModelPicker
					models={pickerModels}
					bind:selectedModel={() => selectedPickerModel, () => {}}
					bind:selectedThinking={() => selectedPickerThinking, () => {}}
					align={layout === 'stacked' ? 'start' : 'end'}
					onSelectModel={(key) => onmodel?.(key)}
					onSelectThinking={(lvl) => onthinking?.(lvl.toLowerCase())}
					onManageKeys={() => void goto('/settings/models')}
				/>
			</div>
		{/if}
	{/if}
{/snippet}

{#snippet summonSlot()}
	{#if !phone && crewOnly.length > 1}
		<div bind:this={summonAnchor} class="ac-pop-anchor">
			<button
				bind:this={summonTriggerEl}
				type="button"
				class="ac-icon-btn"
				aria-label="Bring another crew member into this chat"
				title="Add crew (@)"
				aria-haspopup="menu"
				aria-expanded={summonOpen}
				onclick={() => {
					summonOpen = !summonOpen;
				}}
			>
				<Icon icon={AtSign} size={layout === 'stacked' ? 15 : 16} />
			</button>
			{#if summonOpen}
				<div
					class="ac-pop-menu ac-summon-menu"
					role="menu"
					aria-label="Add crew to chat"
					tabindex="-1"
					onkeydown={handleSummonMenuKeydown}
				>
					<span class="ac-pop-head">Bring into this chat</span>
					{#each crewOnly as opt (opt.name)}
						<button type="button" role="menuitem" class="ac-mention-row" onclick={() => summonAgent(opt)}>
							<Mascot agent={opt.agent} shape={opt.shape} tone={opt.tone} size={20} live />
							<span class="ac-mention-name">{opt.name}</span>
							<span class="ac-mention-role">{opt.role}</span>
						</button>
					{/each}
				</div>
			{/if}
		</div>
	{/if}
{/snippet}

{#snippet micBtn()}
	<button
		type="button"
		class="ac-icon-btn ac-mic-btn"
		data-listening={listening ? 'true' : undefined}
		aria-label={listening ? 'Stop voice input' : m.composer_record()}
		aria-pressed={listening}
		title={listening ? 'Listening… select to stop' : m.composer_record()}
		onclick={toggleVoice}
	>
		<Icon icon={Mic} size={layout === 'stacked' ? 15 : 16} />
	</button>
{/snippet}

{#snippet sendOrStopBtn()}
	{#if joining}
		{#if onstop}
			<button type="button" class="ac-icon-btn ac-stop-next" aria-label={m.reply_stop()} title={m.reply_stop()} onclick={onstop}>
				<Icon icon={Square} size={layout === 'stacked' ? 12 : 13} />
			</button>
		{/if}
		<span class="ac-send-group">
			{#if choosing}<ChoiceMenu
				ariaLabel={m.send_when()}
				align="end"
				compact
				disabled={!canSend}
				choices={[
					{ value: 'next', title: m.queue_next(), detail: m.send_next_detail(), keys: nextKeys },
					{ value: 'after', title: m.send_after(), detail: m.send_after_detail(), keys: afterKeys },
				]}
				onpick={(when) => send(when)}
			>
				{#snippet trigger()}<Icon icon={ChevronDown} size={13} />{/snippet}
			</ChoiceMenu>{/if}
			{@render sendBtn()}
		</span>
	{:else if busy && onstop}
		<button
			type="button"
			class="ac-send-btn ac-stop-btn"
			aria-label={m.reply_stop()}
			title={m.reply_stop()}
			onclick={stopClicked}
		>
			<Icon icon={Square} size={layout === 'stacked' ? 12 : 13} />
		</button>
	{:else}
		{@render sendBtn()}
	{/if}
{/snippet}

{#snippet sendBtn()}
	<button
		type="button"
		class="ac-send-btn"
		data-ready={canSend ? 'true' : undefined}
		aria-label={answering ? answering.label : m.composer_send()}
		aria-describedby={hintId}
		aria-disabled={!canSend ? 'true' : undefined}
		disabled={!canSend}
		onclick={() => send()}
	>
		<Icon icon={ArrowUp} size={layout === 'stacked' ? 14 : 16} />
	</button>
{/snippet}

<div
	class="ac-wrap"
	data-composer
	data-layout={layout}
	data-phone={phone ? 'true' : undefined}
	data-idle={phoneIdle ? 'true' : undefined}
>
	{#if files || notice || noticeText || (planning && !answering)}
		<div class="ac-above">
			{@render files?.()}
			{#if planning && !answering}
				<p class="ac-notice-line" data-said>
					<Icon icon={ListChecks} size={12} />
					<span>{m.mode_plan_note()}</span>
				</p>
			{/if}
			{#if noticeText}
				<p class="ac-notice-line">
					<Icon icon={FilePenLine} size={12} />
					<span>{noticeText}</span>
				</p>
			{/if}
			{@render notice?.()}
		</div>
	{/if}

	<div
		class="ac-pill-shell"
		data-nv-composer
		data-composer-layout={layout}
		data-active={busy}
		data-multiline={multiline ? 'true' : undefined}
	>
		{#if layout === 'stacked'}
			<div class="ac-stacked" data-nv-composer-inner data-answering={answering ? 'true' : undefined}>
				{@render top?.()}
				{@render promptField()}
				<div class="ac-stacked-bar" data-action={action ? 'true' : undefined}>
					<div class="ac-stacked-left">
						{@render attachBtn()}
						{@render modeSlot()}
						{@render modelPickerSlot()}
					</div>
					<span class="ac-spacer"></span>
					<div class="ac-stacked-right">
						{#if action}<div class="ac-action">{@render action()}</div>{/if}
						{@render micBtn()}
						{@render sendOrStopBtn()}
					</div>
				</div>
			</div>
		{:else}
			<div class="ac-pill" data-nv-composer-inner>
				{@render attachBtn()}
				{@render promptField()}
				<div class="ac-actions">
					{@render modeSlot()}
					{@render modelPickerSlot()}
					{@render summonSlot()}
					{@render micBtn()}
					{@render sendOrStopBtn()}
				</div>
			</div>
		{/if}
	</div>

	{#if typeof blocked === 'string'}
		<p id="{id}-blocked" class="ac-blocked">{blocked}</p>
	{/if}

	{#if picking}
		<div
			id="{id}-mentions"
			role="listbox"
			aria-label={m.composer_crew_title()}
			class="ac-mention-pop"
			data-above={pickerAbove ? 'true' : undefined}
		>
			{#each mentionOptions as opt, idx (opt.agent)}
				<button
					id="{id}-mentions-option-{idx}"
					type="button"
					role="option"
					aria-selected={idx === active}
					class="ac-mention-row"
					data-active={idx === active}
					onmousedown={(e) => {
						e.preventDefault();
						pickMention(opt);
					}}
				>
					<Mascot agent={opt.agent} shape={opt.shape} tone={opt.tone} size={20} live />
					<span class="ac-mention-name">{opt.name}</span>
					<span class="ac-mention-role">{opt.role}</span>
				</button>
			{/each}
		</div>
	{/if}
</div>

<style>
	.ac-wrap {
		position: relative;
		z-index: 30;
		width: 100%;
		container-type: inline-size;
	}

	.ac-above {
		display: flex;
		flex-direction: column;
		gap: 8px;
		margin-bottom: 8px;
	}

	.ac-pill-shell {
		border-radius: 28px;
		transition: box-shadow var(--nv-dur-base) var(--nv-ease-out), border-radius var(--nv-dur-fast) ease;
	}

	.ac-pill-shell[data-multiline='true']:not([data-composer-layout='stacked']) {
		border-radius: 22px;
	}

	.ac-pill {
		display: flex;
		align-items: flex-end;
		gap: 8px;
		min-height: 50px;
		padding: 8px 8px 8px 12px;
		border-radius: 26.5px;
		background: var(--nv-surface);
	}

	.ac-pill-shell[data-multiline='true']:not([data-composer-layout='stacked']) .ac-pill {
		border-radius: 20.5px;
	}

	.ac-pill-shell[data-composer-layout='stacked'] {
		border-radius: var(--nv-r-lg);
		padding: 1.5px;
	}

	.ac-pill-shell[data-composer-layout='stacked']:not(:focus-within):not([data-active='true']) {
		box-shadow: none;
	}

	.ac-pill-shell[data-composer-layout='stacked']::before {
		opacity: 0.24;
	}

	@media (forced-colors: active) {
		.ac-pill-shell:focus-within {
			outline: 2px solid Highlight;
			outline-offset: 2px;
		}
	}

	.ac-stacked {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 12px;
		border-radius: calc(var(--nv-r-lg) - 1.5px);
		background: var(--nv-surface);
	}

	.ac-stacked .ac-input {
		width: 100%;
		min-height: 44px;
		padding: 0;
		font-size: 13.5px;
		line-height: 1.45;
		white-space: normal;
		overflow-y: auto;
		overscroll-behavior: contain;
	}

	.ac-stacked[data-answering='true'] .ac-input {
		min-height: 24px;
	}

	.ac-action {
		display: inline-flex;
		flex-shrink: 0;
	}

	@media (pointer: coarse) {
		.ac-action :global(.nv-btn) {
			position: relative;
		}

		.ac-action :global(.nv-btn)::after {
			position: absolute;
			content: '';
			inset: -6px 0;
		}
	}

	.ac-stacked .ac-input::placeholder {
		white-space: normal;
		overflow: visible;
		text-overflow: clip;
	}

	.ac-stacked .ac-input:placeholder-shown {
		white-space: normal;
		overflow: hidden;
		text-overflow: clip;
	}

	.ac-stacked-bar {
		position: relative;
		display: flex;
		align-items: center;
		gap: 4px;
		min-width: 0;
	}

	.ac-stacked-left,
	.ac-stacked-right {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		min-width: 0;
	}

	.ac-stacked-left {
		gap: 0;
		margin-inline-start: 0;
	}

	.ac-stacked-right {
		flex-shrink: 0;
	}

	.ac-spacer {
		flex: 1;
		min-width: 4px;
	}

	.ac-stacked .ac-icon-btn {
		width: 26px;
		height: 26px;
		border-radius: var(--nv-r-sm);
	}

	.ac-stacked .ac-picker-wrap :global(.mp-wrap) {
		position: static;
	}

	.ac-stacked .ac-picker-wrap :global(.mp-trigger) {
		min-height: 28px;
		padding-inline: 4px;
		gap: 4px;
		font-size: 11.5px;
	}

	.ac-stacked .ac-picker-wrap :global(.mp-trigger-think) {
		padding: 0 4px;
		font-size: 10px;
	}

	.ac-stacked .ac-picker-wrap :global(.mp-pop) {
		width: min(296px, 100%);
		inset-inline-start: 0;
	}

	.ac-stacked .ac-send-btn {
		width: 28px;
		height: 28px;
		border-radius: 8px;
	}

	.ac-stacked .ac-pop-anchor {
		position: static;
	}

	.ac-stacked .ac-pop-menu {
		left: auto;
		right: 0;
		width: min(256px, 100%);
		max-width: 100%;
	}

	.ac-input {
		flex: 1;
		min-width: 0;
		min-height: 36px;
		max-height: 180px;
		padding: 8px 4px;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 14.5px;
		line-height: 1.45;
		resize: none;
		font-family: inherit;
		overscroll-behavior: contain;
	}

	.ac-input::placeholder {
		color: var(--nv-text-3);
		text-overflow: ellipsis;
		overflow: hidden;
		white-space: nowrap;
	}

	.ac-input:placeholder-shown {
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.ac-actions {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		flex-shrink: 0;
		padding-bottom: 0;
	}

	.ac-icon-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 34px;
		height: 34px;
		border-radius: 999px;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
		flex-shrink: 0;
		touch-action: manipulation;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.ac-icon-btn:hover {
			background: var(--nv-surface-2);
			color: var(--nv-text);
		}
	}

	.ac-icon-btn:not(:disabled):active {
		transform: scale(0.96);
	}

	.ac-mic-btn[data-listening='true'] {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		animation: ac-mic-pulse 1.4s ease-in-out infinite;
	}

	@keyframes ac-mic-pulse {
		0%,
		100% {
			box-shadow: 0 0 0 0 color-mix(in oklab, var(--nv-accent) 40%, transparent);
		}
		50% {
			box-shadow: 0 0 0 6px transparent;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.ac-mic-btn[data-listening='true'] {
			animation: none;
		}
	}

	.ac-picker-wrap {
		min-width: 0;
		flex-shrink: 1;
	}

	.ac-model-pill {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		height: 32px;
		max-width: 196px;
		padding: 0 12px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
		flex-shrink: 1;
		min-width: 0;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ac-model-pill :global(svg) {
		flex-shrink: 0;
	}

	.ac-model-pill:not(:disabled):active {
		transform: scale(0.96);
	}

	@media (hover: hover) and (pointer: fine) {
		.ac-model-pill:hover {
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
		}
	}

	.ac-model-pill-name {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ac-send-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 34px;
		height: 34px;
		border-radius: 999px;
		border: 0;
		background: color-mix(in oklab, var(--nv-accent) 42%, var(--nv-surface-2));
		color: var(--nv-accent-ink);
		cursor: default;
		flex-shrink: 0;
		touch-action: manipulation;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	.ac-send-btn[data-ready='true'] {
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		cursor: pointer;
	}

	@media (hover: hover) and (pointer: fine) {
		.ac-send-btn[data-ready='true']:hover {
			opacity: 0.92;
		}
	}

	.ac-send-btn[data-ready='true']:not(:disabled):active {
		transform: scale(0.96);
	}

	.ac-stop-btn {
		background: var(--nv-text);
		color: var(--nv-bg);
		cursor: pointer;
	}

	.ac-stop-next {
		color: var(--nv-text);
	}

	.ac-send-group {
		display: inline-flex;
		align-items: center;
		gap: 2px;
	}

	.ac-pop-anchor {
		position: relative;
	}

	.ac-pop-menu {
		position: absolute;
		right: 0;
		bottom: calc(100% + 8px);
		z-index: 60;
		max-height: 320px;
		overflow-y: auto;
		overscroll-behavior: contain;
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding: 8px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-elevated);
		box-shadow: var(--nv-panel-shadow), var(--nv-shadow-float);
		transform-origin: bottom right;
	}

	.ac-summon-menu {
		width: min(256px, calc(100cqi - 16px));
	}

	@media (prefers-reduced-motion: no-preference) {
		.ac-pop-menu {
			transition:
				opacity var(--nv-dur-fast) var(--nv-ease-out),
				transform var(--nv-dur-fast) var(--nv-ease-out);
		}

		@starting-style {
			.ac-pop-menu {
				opacity: 0;
				transform: translateY(4px) scale(0.96);
			}
		}
	}

	.ac-pop-head {
		padding: 4px 8px;
		font-size: 11px;
		font-weight: 600;
		color: var(--nv-text-3);
	}

	.ac-blocked {
		margin: 8px 0 0 16px;
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.ac-mention-pop {
		position: absolute;
		left: 12px;
		right: 12px;
		top: calc(100% + 8px);
		z-index: 60;
		max-width: 300px;
		max-height: 240px;
		overflow-y: auto;
		overscroll-behavior: contain;
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding: 8px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-elevated);
		box-shadow: var(--nv-panel-shadow), var(--nv-shadow-float);
		transform-origin: top left;
	}

	.ac-mention-pop[data-above='true'] {
		top: auto;
		bottom: calc(100% + 8px);
		transform-origin: bottom left;
	}

	.ac-mention-row {
		display: flex;
		align-items: center;
		gap: 8px;
		width: 100%;
		padding: 8px 12px;
		border-radius: var(--nv-r-md);
		border: 0;
		background: transparent;
		color: var(--nv-text);
		text-align: left;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease;
	}

	.ac-mention-row[data-active='true'] {
		background: var(--nv-surface-2);
	}

	@media (hover: hover) and (pointer: fine) {
		.ac-mention-row:hover {
			background: var(--nv-surface-2);
		}
	}

	.ac-mention-name {
		font-size: 13px;
		font-weight: 600;
		color: var(--nv-text);
		flex-shrink: 0;
	}

	.ac-mention-role {
		flex: 1;
		min-width: 0;
		font-size: 12px;
		color: var(--nv-text-3);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ac-wrap[data-phone='true'] {
		padding: 12px 12px calc(12px + env(safe-area-inset-bottom, 0px));
		background: linear-gradient(
			to top,
			var(--nv-bg) 68%,
			color-mix(in oklab, var(--nv-bg) 0%, transparent) 100%
		);
		transition: padding-inline var(--nv-dur-base) var(--nv-ease-out);
	}

	.ac-wrap[data-phone='true'][data-idle='true']:not([data-layout='stacked']) {
		padding-inline: 16px;
	}

	.ac-wrap[data-phone='true'][data-layout='stacked'] {
		padding: 8px 12px calc(12px + env(safe-area-inset-bottom, 0px));
	}

	.ac-wrap[data-phone='true'] .ac-pill {
		min-height: 50px;
		padding: 8px 8px 8px 12px;
		background: color-mix(in oklab, var(--nv-surface) 92%, transparent);
		backdrop-filter: blur(16px);
		-webkit-backdrop-filter: blur(16px);
	}

	.ac-wrap[data-phone='true'] .ac-input {
		font-size: 16px;
	}

	.ac-wrap[data-phone='true'] .ac-icon-btn,
	.ac-wrap[data-phone='true'] .ac-send-btn {
		width: 36px;
		height: 36px;
	}

	.ac-wrap[data-phone='true'] .ac-stacked .ac-icon-btn,
	.ac-wrap[data-phone='true'] .ac-stacked .ac-send-btn {
		width: 34px;
		height: 34px;
		border-radius: 8px;
	}

	.ac-wrap[data-phone='true'] .ac-stacked .ac-input {
		font-size: 16px;
		padding: 0;
	}

	@media (max-width: 640px), (pointer: coarse) {
		.ac-stacked .ac-icon-btn,
		.ac-stacked .ac-send-btn {
			width: 34px;
			height: 34px;
		}
	}

	.ac-notice-line {
		margin: 0;
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 0 4px;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.ac-notice-line[data-said] {
		font-family: inherit;
		font-size: 12px;
	}

	.ac-notice-line :global(svg) {
		flex-shrink: 0;
	}

	.ac-notice-line span {
		min-width: 0;
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	@media (max-width: 768px), (pointer: coarse) {
		.ac-input {
			font-size: 16px;
		}

		.ac-stacked .ac-input {
			font-size: 16px;
			padding: 0;
		}
	}

	@container (max-width: 440px) {
		.ac-pill {
			padding: 8px 4px 8px 8px;
			gap: 4px;
		}

		.ac-pill .ac-input {
			padding: 8px 4px;
		}

		.ac-actions {
			gap: 4px;
		}

		.ac-pill .ac-picker-wrap :global(.mp-trigger-name),
		.ac-pill .ac-picker-wrap :global(.mp-trigger-think) {
			display: none;
		}

		.ac-pill .ac-picker-wrap :global(.mp-trigger) {
			padding-inline: 8px;
			gap: 2px;
		}
	}

	@container (max-width: 400px) {
		.ac-stacked-bar[data-action='true'] :global(:is(.mp-trigger-name, .mp-trigger-think, .ac-model-pill-name)) {
			position: absolute;
			overflow: hidden;
			width: 1px;
			height: 1px;
			clip-path: inset(50%);
		}

		.ac-stacked-bar[data-action='true'] .ac-model-pill {
			padding-inline: 8px;
		}
	}

	@container (max-width: 310px) {
		.ac-stacked .ac-picker-wrap :global(.mp-trigger-think) {
			display: none;
		}
	}

	@container (max-width: 340px) {
		.ac-pill {
			padding: 4px;
			gap: 4px;
		}

		.ac-input {
			padding: 8px 4px;
		}

		.ac-wrap:not([data-phone='true']) .ac-pill .ac-icon-btn,
		.ac-wrap:not([data-phone='true']) .ac-pill .ac-send-btn {
			width: 30px;
			height: 30px;
		}

		.ac-picker-wrap :global(.mp-trigger) {
			padding-inline: 4px;
			gap: 2px;
		}
	}

	@media (max-width: 359px) {
		.ac-wrap[data-phone='true'][data-idle='true'] {
			padding-inline: 12px;
		}
	}
</style>
