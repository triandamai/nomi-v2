<script lang="ts">
	import { ArrowUpRight, Calendar, Check, CornerDownRight, Eye, FileText, HardDrive, Info, Mail, Plug, ShieldCheck, Table, Unplug } from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { m } from '$lib/paraglide/messages';
	import { formText, type ReplyBlock } from '$lib/adapters/blocks';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import { approvalPreview, recipientOf, sendsEmail, sendsSomething } from '$lib/adapters/phoneChat';
	import ApprovalCard from '$lib/ui/blocks/ApprovalCard.svelte';
	import ChartCard from '$lib/ui/blocks/ChartCard.svelte';
	import ClarifyCard from '$lib/ui/blocks/ClarifyCard.svelte';
	import CodeDiffCard from '$lib/ui/blocks/CodeDiffCard.svelte';
	import CrewActionCard from '$lib/ui/blocks/CrewActionCard.svelte';
	import DataViewCard from '$lib/ui/blocks/DataViewCard.svelte';
	import InteractiveFormCard from '$lib/ui/blocks/InteractiveFormCard.svelte';
	import PictureLine from '$lib/chat/build/PictureLine.svelte';
	import MediaBlock, { type MediaSource } from '$lib/ui/blocks/MediaBlock.svelte';
	import MessageArtifactCard from '$lib/ui/blocks/MessageArtifactCard.svelte';
	import ProgressBlock from '$lib/ui/blocks/ProgressBlock.svelte';
	import RunStateCard from '$lib/ui/blocks/RunStateCard.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import { projectHref, projectLine } from './projectCard';
	import { clock } from './dates';
	import { callJson } from './client';
	import PlanBlock from './PlanBlock.svelte';
	import type { BuildContext } from './build/context';
	import PlanReview from './build/PlanReview.svelte';
	import LineNote from './build/LineNote.svelte';
	import ReadyCard from './build/ReadyCard.svelte';
	import { helpDraft } from '$lib/settings/helpDraft.svelte';
	import type { PhoneFlows } from './phoneFlows.svelte';

	type Props = {
		blocks: ReplyBlock[];
		api: string;
		messageId: string;
		agentName: string;
		language: string;
		timeZone?: string;
		now: Date;
		working: boolean;
		latest: boolean;
		onsend: (text: string) => void;
		phone?: boolean;
		flows?: PhoneFlows;
		onreload?: () => unknown;
		chatId?: string;
		onanswer?: () => void;
		sentAt?: string;
		fresh?: boolean;
		opening?: { seconds: number; onstay: () => void };
		build?: BuildContext | null;
		newestPlan?: boolean;
		newestReady?: boolean;
		looks?: boolean;
		onOpenSourceFile?: (source: MediaSource) => void;
	};
	let {
		blocks,
		api,
		messageId,
		agentName,
		language,
		timeZone,
		now,
		working,
		latest,
		onsend,
		phone = false,
		flows,
		onreload,
		chatId = '',
		onanswer,
		sentAt = '',
		fresh = false,
		opening,
		build = null,
		newestPlan = true,
		newestReady = true,
		looks = false,
		onOpenSourceFile,
	}: Props = $props();

	let connectShown = $state<Record<string, boolean>>({});
	let forgotten = $state<Record<string, boolean>>({});
	let deciding = $state<string | null>(null);
	let answered = $state<Record<string, string>>({});
	let decided = $state<Partial<Record<string, 'approved' | 'rejected'>>>({});
	let decidedAt = $state<Record<string, string>>({});
	let reminders = $state<Partial<Record<string, 'done' | 'snoozed' | 'gone'>>>({});
	let announce = $state('');

	async function forget(id: string) {
		const done = await callJson(`${api}/memory/${encodeURIComponent(id)}`, { method: 'DELETE' });
		if (done.ok) forgotten = { ...forgotten, [id]: true };
	}

	function send(key: string, text: string) {
		if (!text) return;
		answered = { ...answered, [key]: text };
		onsend(text);
	}

	async function keepAnswers(block: Extract<ReplyBlock, { kind: 'clarify' }>, answers: string[][]): Promise<boolean> {
		const body = { answers: block.ids.map((id, index) => ({ question_id: id, values: answers[index] })) };
		const kept = await callJson(`${api}/messages/${messageId}/answers`, { method: 'POST', body });
		if (kept.ok) await onreload?.();
		return kept.ok;
	}

	async function decide(block: Extract<ReplyBlock, { kind: 'approval' }>, decision: 'approve' | 'deny') {
		if (deciding) return;
		deciding = block.key;
		const result = await callJson(`${api}/messages/${messageId}/approval`, { method: 'PUT', body: { decision, remember: false } });
		deciding = null;
		if (!result.ok && result.status === 409 && onreload) return void onreload();
		if (!result.ok) return void toasts.show({ kind: 'error', title: m.approval_failed() });
		decided = { ...decided, [block.key]: decision === 'approve' ? 'approved' : 'rejected' };
		decidedAt = { ...decidedAt, [block.key]: new Date().toISOString() };
		if (phone && sendsEmail(block.tool)) {
			const recipient = recipientOf(block.fields) ?? '';
			announce = decision === 'approve' ? m.phone_approval_announce_sent({ recipient }) : m.phone_approval_announce_not_sent();
		}
	}

	async function remind(block: Extract<ReplyBlock, { kind: 'reminder' }>, action: 'done' | 'snooze') {
		const result = await callJson(`${api}/reminders/${block.id}`, { method: 'POST', body: action === 'snooze' ? { action, minutes: 30 } : { action } });
		if (result.ok) reminders = { ...reminders, [block.key]: action === 'done' ? 'done' : 'snoozed' };
		else if (result.status === 404) reminders = { ...reminders, [block.key]: 'gone' };
		else toasts.show({ kind: 'error', title: m.reminder_failed() });
	}

	const when = (iso: string) => new Date(iso).toLocaleString(language, { weekday: 'short', day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit', timeZone });
	const cellText = (cell: unknown): string => (typeof cell === 'object' && cell !== null && 'value' in cell ? String((cell as { value: unknown }).value ?? '') : String(cell ?? ''));
	const CONNECT_GLYPH: Record<string, typeof Plug> = {
		calendar: Calendar,
		gmail: Mail,
		drive: HardDrive,
		docs: FileText,
		sheets: Table,
	};
</script>

{#if phone}<p class="sr-only" aria-live="polite">{announce}</p>{/if}

<div class="rb-stack">
	{#each blocks as block (block.key)}
		<div class="rb-item">
			{#if block.kind === 'clarify' && !block.blocking}
				<ClarifyCard
					kind="questions"
					blocking={false}
					name={agentName}
					title={block.title}
					questions={block.questions}
					answers={block.answers}
					settled={!working || !latest}
					onSubmit={(answers) => keepAnswers(block, answers)}
				/>
			{:else if block.kind === 'clarify'}
				{@const here = phone ? flows?.answered[block.key] : undefined}
				{#if answered[block.key] || here || !latest}
					<button type="button" class="rb-answered">
						<span class="rb-answered-icon" aria-hidden="true"><Icon icon={Check} size={13} /></span>
						<span class="rb-answered-title">
							{block.questions.length === 1 ? m.clarify_asked_one() : m.clarify_asked({ count: String(block.questions.length) })}
						</span>
						<span class="rb-answered-meta">{answered[block.key] ?? block.asked.join(' · ')}</span>
					</button>
				{:else}
					<p class="rb-waiting">{m.clarify_waiting()}</p>
				{/if}
			{:else if block.kind === 'approval'}
				{@const status = decided[block.key] ?? block.status}
				{@const email = sendsEmail(block.tool)}
				{@const recipient = recipientOf(block.fields)}
				{@const at = decidedAt[block.key] ?? block.decidedAt}
				{@const preview = approvalPreview(block.fields)}
				<ApprovalCard
					agent={block.agent}
					title={status !== 'pending' && email && recipient ? (status === 'approved' ? m.phone_approval_sent({ agent: agentName, recipient }) : m.phone_approval_not_sent({ agent: agentName, recipient })) : block.title}
					tool={block.tool}
					fields={block.fields.length > 0 ? block.fields : preview.to ? [{ key: 'To', value: preview.to }] : []}
					{status}
					decidedAt={at ? clock(at, timeZone) : undefined}
					resultUrl={block.resultUrl}
					remembered={block.remembered}
					busy={deciding === block.key}
					approveLabel={m.approval_approve()}
					denyLabel={sendsSomething(block.tool) ? m.phone_approval_dont_send() : m.approval_reject()}
					onApprove={status === 'pending' ? () => void decide(block, 'approve') : undefined}
					onDeny={status === 'pending' ? () => void decide(block, 'deny') : undefined}
				/>
			{:else if block.kind === 'plan' && block.parts && build}
				<PlanReview
					{api}
					title={block.title}
					version={block.version}
					parts={block.parts}
					started={block.started}
					newest={newestPlan}
					canChange={build.canChange}
					{phone}
					onreload={() => onreload?.()}
					onbuilt={() => build?.setMode('build')}
				/>
			{:else if block.kind === 'plan'}
				<PlanBlock
					{api}
					agentSessionId={block.agentSessionId}
					planId={block.planId}
					title={block.title}
					agent={'rena' as CrewId}
					name={agentName}
					{working}
					onstop={() => onsend('stop')}
					{onsend}
					{phone}
					{flows}
					{messageId}
				/>
			{:else if block.kind === 'ready'}
				<ReadyCard
					pages={block.pages}
					leftOut={block.leftOut}
					problems={block.problems}
					first={block.first}
					newest={newestReady}
					onopen={(path) => build?.openPage(path)}
					onShare={build?.share}
					onPublish={build?.publish}
					onLooks={looks && build?.canChange ? () => onsend(m.ready_looks_ask()) : undefined}
					onHelp={build ? () => helpDraft.fill({ text: m.note_help_text({ project: build.project.name, problems: block.problems.join('; ') }), project: build.project }) : undefined}
					onRetry={build?.canChange ? () => onsend(m.ready_retry_ask({ problems: block.problems.join('; ') })) : undefined}
				/>
			{:else if block.kind === 'todo'}
				<ProgressBlock kind="todo" title={m.todo_subject()} agent={block.agent} todoItems={block.items} />
			{:else if block.kind === 'stepper'}
				<ProgressBlock kind="stepper" title={block.title} steps={block.steps} />
			{:else if block.kind === 'timeline'}
				<ProgressBlock kind="timeline" title={block.title} events={block.events} />
			{:else if block.kind === 'task'}
				<ProgressBlock
					kind="task"
					agent={block.agent ?? 'nomi'}
					title={block.title}
					detail={block.detail}
					status={block.status}
					progress={block.progress}
					eta={block.eta}
				/>
			{:else if block.kind === 'table'}
				<DataViewCard
					kind="table"
					title={block.title}
					source={block.source}
					columns={block.columns}
					rows={block.rows.map((row) => row.map(cellText))}
				/>
			{:else if block.kind === 'comparison'}
				<DataViewCard
					kind="comparison"
					title={block.title}
					options={block.options}
					comparisonRows={block.rows}
					recommended={block.recommended}
					verdict={block.verdict}
				/>
			{:else if block.kind === 'list'}
				<DataViewCard kind="list" title={block.title} listStyle={block.style} items={block.items} />
			{:else if block.kind === 'answer'}
				<DataViewCard kind="answer" label={block.label} value={block.value} detail={block.detail} tone={block.tone} />
			{:else if block.kind === 'card'}
				<DataViewCard
					kind="card"
					eyebrow={block.eyebrow}
					title={block.title}
					subtitle={block.subtitle}
					highlight={block.highlight}
					fields={block.fields}
					body={block.body}
					link={block.link}
					actions={block.actions}
					tone={block.tone}
					onAction={(msg) => send(block.key, msg)}
				/>
			{:else if block.kind === 'chart'}
				<ChartCard chart={block.chart} title={block.title} labels={block.labels} series={block.series} format={block.format} />
			{:else if block.kind === 'decision'}
				{#if answered[block.key]}
					<div class="rb-note">
						<Icon icon={Info} size={14} />
						<span>{m.block_answered({ answer: answered[block.key] })}</span>
					</div>
				{:else}
					<ClarifyCard
						kind="decision"
						question={block.question}
						options={block.options}
						onPickDecision={(choice) => send(block.key, choice)}
					/>
				{/if}
			{:else if block.kind === 'form'}
				{#if answered[block.key]}
					<div class="rb-note">
						<Icon icon={Info} size={14} />
						<span>{m.block_sent()}</span>
					</div>
				{:else}
					<InteractiveFormCard
						kind="form"
						agent={block.agent}
						title={block.title}
						intro={block.intro}
						fields={block.fields}
						submitLabel={block.submitLabel ?? m.form_send()}
						onSubmitForm={(values) => send(block.key, formText(block.title, block.fields, values))}
					/>
				{/if}
			{:else if block.kind === 'selection'}
				{#if answered[block.key]}
					<div class="rb-note">
						<Icon icon={Info} size={14} />
						<span>{m.block_answered({ answer: answered[block.key] })}</span>
					</div>
				{:else}
					<InteractiveFormCard
						kind="selection"
						agent={block.agent}
						question={block.question}
						items={block.items}
						initialSelected={block.selected}
						confirmLabel={block.confirmLabel ?? m.selection_confirm()}
						per={block.per}
						onConfirmSelection={(indices) => send(block.key, indices.map((idx) => block.items[idx].name).join(', ') || m.selection_none())}
					/>
				{/if}
			{:else if block.kind === 'cart'}
				<InteractiveFormCard
					kind="cart"
					title={block.title}
					store={block.store}
					cartItems={block.items}
					subtotal={block.subtotal}
					delivery={block.delivery}
					total={block.total}
					note={block.note}
					checkoutHref={block.checkoutHref}
				/>
			{:else if block.kind === 'code'}
				<CodeDiffCard kind="code" code={block.code} language={block.language} file={block.file} />
			{:else if block.kind === 'diff'}
				<CodeDiffCard kind="diff" files={block.files} />
			{:else if block.kind === 'shell'}
				<CodeDiffCard kind="shell" command={block.command} output={block.output} exitCode={block.exitCode} cwd={block.cwd} />
			{:else if block.kind === 'sources'}
				<MediaBlock kind="sources" sources={block.sources} onOpenFile={onOpenSourceFile} />
			{:else if block.kind === 'pictures'}
				<PictureLine pictures={block.pictures} />
			{:else if block.kind === 'image'}
				<MediaBlock kind="image" images={[{ url: block.url, aspect: block.aspect }]} />
			{:else if block.kind === 'voice'}
				<MediaBlock kind="voice" audioUrl={block.url} transcript={block.text} voiceLabel={m.voice_recording()} />
			{:else if block.kind === 'memory_used'}
				{#if block.facts.length > 0}
					<MediaBlock kind="memory" memoryMode="used" facts={block.facts} />
				{/if}
			{:else if block.kind === 'memory_saved'}
				{#if block.facts.length > 0}
					{@const allUndone = block.ids.length > 0 && block.ids.every((id) => forgotten[id])}
					<MediaBlock
						kind="memory"
						memoryMode="saved"
						facts={block.facts}
						undone={allUndone}
						onUndoMemory={() => {
							for (const id of block.ids) {
								if (id) void forget(id);
							}
						}}
					/>
				{/if}
			{:else if block.kind === 'link'}
				<CrewActionCard
					kind="link"
					href={block.href}
					host={block.host}
					title={block.title}
					description={block.description}
					image={block.image}
				/>
			{:else if block.kind === 'boundary'}
				<CrewActionCard
					kind="boundary"
					title={block.title}
					reason={block.reason}
					alternatives={block.alternatives}
					onAlternative={(alt) => {
						if (alt.message) onsend(alt.message);
					}}
				/>
			{:else if block.kind === 'reminder'}
				{@const state = reminders[block.key]}
				<CrewActionCard
					kind="reminder"
					title={block.title}
					notes={block.notes}
					dueAt={state === 'done' ? m.reminder_done() : state === 'snoozed' ? m.reminder_snoozed() : state === 'gone' ? m.reminder_gone() : when(block.dueAt)}
					recurrence={block.recurrence}
					done={state === 'done'}
					onDone={state ? undefined : () => void remind(block, 'done')}
					onSnooze={state ? undefined : () => void remind(block, 'snooze')}
				/>
			{:else if block.kind === 'connect'}
				<CrewActionCard
					kind="connect"
					agent={block.agent}
					service={block.service}
					reason={block.reason === 'key_rejected' ? m.connect_key_rejected({ service: block.service }) : block.reason === 'service_not_allowed' ? m.connect_not_allowed({ service: block.service }) : m.connect_why({ service: block.service })}
					scopes={block.services}
					onConnect={() => void goto('/settings/connections')}
				/>
				{#if phone && block.reason !== 'key_rejected' && block.reason !== 'service_not_allowed'}
					{@const connectGlyph = CONNECT_GLYPH[block.services[0] ?? ''] ?? Plug}
					{@const connectTitle = block.provider === 'google' ? m.phone_connect_title_google({ service: block.service }) : m.phone_connect_sheet_title({ service: block.service })}
					<Dialog
						open={latest && !working && connectShown[block.key] !== false}
						title={connectTitle}
						subtitle={m.phone_connect_needs({ agent: agentName })}
						onclose={() => {
							connectShown = { ...connectShown, [block.key]: false };
						}}
					>
						<div class="rb-connect">
							<div class="rb-connect-head">
								<span class="rb-connect-badge" aria-hidden="true">
									<Icon icon={connectGlyph} size={20} />
								</span>
								<p class="rb-connect-lead">{m.phone_connect_lead()}</p>
							</div>
							<p class="rb-connect-point">
								<span class="rb-connect-ic"><Icon icon={Eye} size={16} /></span>
								<span>{m.phone_connect_only()}</span>
							</p>
							<p class="rb-connect-point">
								<span class="rb-connect-ic rb-connect-ic-accent"><Icon icon={ShieldCheck} size={16} /></span>
								<span>{m.phone_connect_asks()}</span>
							</p>
							<p class="rb-connect-point">
								<span class="rb-connect-ic"><Icon icon={Unplug} size={16} /></span>
								<span>{m.phone_connect_disconnect()}</span>
							</p>
							{#if block.provider === 'google' || block.provider === 'github'}
								<form method="POST" action="/settings/connections?/{block.provider}" class="rb-connect-form">
									{#each block.services as one (one)}
										<input type="hidden" name="service" value={one} />
									{/each}
									<input type="hidden" name="resume" value={chatId} />
									<Button type="submit" variant="primary">
										<span>{block.provider === 'google' ? m.phone_connect_with_google() : m.phone_connect_with_github()}</span>
										<Icon icon={ArrowUpRight} size={16} />
									</Button>
								</form>
							{:else}
								<Button variant="primary" href="/settings/connections">
									<span>{m.phone_connect_open_connections()}</span>
									<Icon icon={ArrowUpRight} size={16} />
								</Button>
							{/if}
							<Button
								variant="secondary"
								onclick={() => {
									connectShown = { ...connectShown, [block.key]: false };
									setTimeout(() => onanswer?.());
								}}
							>
								{m.phone_connect_answer({ agent: agentName })}
							</Button>
						</div>
					</Dialog>
				{/if}
			{:else if block.kind === 'stopped' && build}
				<LineNote
					text={m.note_stopped()}
					actionLabel={latest && !working && !answered[block.key] && build.canChange ? m.reply_continue() : undefined}
					onaction={() => send(block.key, m.stopped_resume_message())}
				/>
			{:else if block.kind === 'stopped'}
				<RunStateCard
					kind="stopped"
					tasks={block.tasks}
					primaryLabel={latest && !working && !answered[block.key] ? 'Resume' : undefined}
					onPrimary={() => send(block.key, m.stopped_resume_message())}
				/>
			{:else if block.kind === 'summary'}
				<RunStateCard kind="summary" replacedCount={block.replaced} />
			{:else if block.kind === 'project'}
				<MessageArtifactCard
					kind="project"
					title={block.name}
					status={projectLine(block.type, fresh, sentAt, timeZone)}
					url=""
					href={projectHref(block.projectId)}
					openLabel={m.project_card_open()}
					stayLabel={m.project_card_stay()}
					countdownSeconds={opening?.seconds ?? null}
					onStay={opening?.onstay}
				/>
			{:else if block.kind === 'replies'}
				{#if latest && !working && !answered[block.key]}
					<div class="rb-replies">
						{#each block.replies as reply (reply)}
							<button type="button" class="rb-reply-btn" onclick={() => send(block.key, reply)}>
								<Icon icon={CornerDownRight} size={13} />
								<span>{reply}</span>
							</button>
						{/each}
					</div>
				{/if}
			{:else if block.kind === 'unsupported'}
				<div class="rb-note">
					<Icon icon={Info} size={14} />
					<span>{m.block_unsupported({ view: block.view })}</span>
				</div>
			{/if}
		</div>
	{/each}
</div>

<style>
	.rb-stack {
		display: flex;
		width: 100%;
		min-width: 0;
		flex-direction: column;
		gap: 10px;
	}

	.rb-item {
		width: 100%;
		min-width: 0;
		transition: opacity var(--nv-dur-base) var(--nv-ease-out), transform var(--nv-dur-base) var(--nv-ease-out);
	}

	@media (prefers-reduced-motion: no-preference) {
		@starting-style {
			.rb-item {
				opacity: 0;
				transform: translateY(6px);
			}
		}
	}

	.rb-waiting {
		margin: 0;
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
	}

	.rb-answered {
		display: flex;
		width: 100%;
		align-items: center;
		gap: 8px;
		padding: 10px 14px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		text-align: start;
		cursor: default;
	}

	.rb-answered-icon {
		display: inline-flex;
		color: var(--nv-accent-text);
		flex-shrink: 0;
	}

	.rb-answered-title {
		font-weight: 600;
		color: var(--nv-text);
		flex-shrink: 0;
	}

	.rb-answered-meta {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		color: var(--nv-text-3);
	}

	.rb-note {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		padding: 8px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
	}

	.rb-replies {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	.rb-reply-btn {
		display: inline-flex;
		min-height: 36px;
		align-items: center;
		gap: 6px;
		padding: 6px 12px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: var(--nv-text-control);
		font-weight: 500;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: border-color var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.rb-reply-btn:active {
		transform: scale(0.97);
	}

	@media (hover: hover) and (pointer: fine) {
		.rb-reply-btn:hover {
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
		}
	}

	@media (max-width: 640px) {
		.rb-replies {
			flex-direction: column;
		}

		.rb-reply-btn {
			width: 100%;
			min-height: 44px;
			border-radius: var(--nv-r-md);
		}
	}

	.rb-connect {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.rb-connect :global(.nv-btn) {
		width: 100%;
		min-height: 44px;
	}

	.rb-connect-form {
		width: 100%;
	}

	.rb-connect-head {
		display: flex;
		align-items: center;
		gap: 12px;
	}

	.rb-connect-badge {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 44px;
		height: 44px;
		border-radius: 12px;
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		flex-shrink: 0;
	}

	.rb-connect-lead {
		margin: 0;
		flex: 1;
		min-width: 0;
		font-size: 14px;
		line-height: 1.45;
		color: var(--nv-text);
	}

	.rb-connect-point {
		margin: 0;
		display: flex;
		align-items: center;
		gap: 10px;
		font-size: 13.5px;
		line-height: 1.45;
		color: var(--nv-text-2);
	}

	.rb-connect-ic {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-text-3);
	}

	.rb-connect-ic-accent {
		color: var(--nv-accent-text);
	}
</style>
