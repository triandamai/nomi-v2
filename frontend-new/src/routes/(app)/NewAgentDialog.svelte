<script lang="ts">
	import { Check, X } from '@lucide/svelte';
	import { goto, invalidate } from '$app/navigation';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import { isAgentShape, isAgentTone, type AgentShapeName, type AgentTone } from '$lib/agentShapes';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { toasts } from '$lib/toasts';

	type Props = {
		open: boolean;
		onclose: () => void;
	};

	let { open = $bindable(false), onclose }: Props = $props();

	const COLOR_OPTIONS: { id: AgentTone; label: string }[] = [
		{ id: 'glow', label: 'Mint' },
		{ id: 'dusk', label: 'Lavender' },
		{ id: 'ember', label: 'Coral' },
		{ id: 'citrus', label: 'Amber' },
		{ id: 'bloom', label: 'Rose' },
		{ id: 'sky', label: 'Sky' },
		{ id: 'tide', label: 'Teal' },
		{ id: 'slate', label: 'Slate' },
	];

	const SHAPE_OPTIONS: { id: AgentShapeName; label: string; motion: string }[] = [
		{ id: 'cookie9', label: 'Cookie', motion: 'wobble' },
		{ id: 'clover4', label: 'Clover', motion: 'bounce' },
		{ id: 'flower5', label: 'Flower', motion: 'orbit' },
		{ id: 'sunny8', label: 'Sunny', motion: 'pulse' },
		{ id: 'clover3', label: 'Blob', motion: 'wobble' },
		{ id: 'puffy7', label: 'Cloud', motion: 'bounce' },
		{ id: 'burst16', label: 'Starburst', motion: 'spin' },
		{ id: 'wave10', label: 'Wave', motion: 'orbit' },
		{ id: 'soft-square', label: 'Squircle', motion: 'wobble' },
		{ id: 'cookie6', label: 'Pebble', motion: 'pulse' },
		{ id: 'sunny12', label: 'Sunburst', motion: 'spin' },
	];

	type ServerTemplate = {
		key: string;
		name: string;
		role: string;
		soul?: string;
		shape?: string;
		tone?: string;
	};

	const FALLBACK_SUGGESTIONS: {
		key?: string;
		job: string;
		name: string;
		soul?: string;
		shape?: AgentShapeName;
		tone?: AgentTone;
	}[] = [
		{ job: 'Keep my inbox at zero and draft quick replies', name: 'Inbox Helper', shape: 'clover4', tone: 'sky' },
		{ job: 'Chase unpaid invoices and send gentle payment reminders', name: 'Invoice Chaser', shape: 'sunny8', tone: 'ember' },
		{ job: 'Prep my meetings with quick agendas and notes', name: 'Meeting Prep', shape: 'flower5', tone: 'dusk' },
	];

	let step = $state<1 | 2>(1);
	let job = $state('');
	let name = $state('');
	let templateSoul = $state('');
	let selectedTemplateKey = $state<string | undefined>(undefined);
	let templates = $state<ServerTemplate[]>([]);
	let templatesLoaded = $state(false);
	let shape = $state<AgentShapeName>('clover4');
	let tone = $state<AgentTone>('glow');
	let pickedColor = $state(false);
	let busy = $state(false);
	let errorText = $state<string | null>(null);
	let jobInput = $state<HTMLTextAreaElement>();
	let nameInput = $state<HTMLInputElement>();

	const suggestions = $derived(
		templates.length > 0
			? templates.slice(0, 4).map((t) => ({
					key: t.key,
					job: t.role,
					name: t.name,
					soul: t.soul,
					shape: isAgentShape(t.shape) ? t.shape : undefined,
					tone: isAgentTone(t.tone) ? t.tone : undefined,
				}))
			: FALLBACK_SUGGESTIONS,
	);

	const activeMotion = $derived(SHAPE_OPTIONS.find((s) => s.id === shape)?.motion ?? 'wobble');
	const previewTone = $derived<AgentTone>(step === 1 && !pickedColor ? 'slate' : tone);
	const previewName = $derived(step === 1 ? 'Your new crew' : name.trim() || 'Your new crew');
	const showPreviewRole = $derived(
		Boolean(job.trim()) && job.trim().toLowerCase() !== previewName.toLowerCase(),
	);

	$effect(() => {
		if (open) {
			step = 1;
			errorText = null;
			requestAnimationFrame(() => jobInput?.focus());
			if (!templatesLoaded) {
				templatesLoaded = true;
				void fetch('/crew')
					.then((res) => (res.ok ? res.json() : null))
					.then((data: { templates?: ServerTemplate[] } | null) => {
						if (data?.templates?.length) templates = data.templates;
					})
					.catch(() => undefined);
			}
		}
	});

	function suggestNameFromJob(text: string): string {
		const cleaned = text.trim();
		const preset = suggestions.find((s) => s.job.toLowerCase() === cleaned.toLowerCase());
		if (preset) return preset.name;
		const words = cleaned
			.replace(/[^a-zA-Z0-9\s]/g, ' ')
			.split(/\s+/)
			.filter((w) => w.length > 2 && !['the', 'and', 'for', 'with', 'that', 'this', 'help', 'keep'].includes(w.toLowerCase()))
			.slice(0, 2)
			.map((w) => w.charAt(0).toUpperCase() + w.slice(1).toLowerCase());
		return words.length > 0 ? words.join(' ') : 'My Crew';
	}

	function goNext() {
		if (!job.trim()) return;
		errorText = null;
		if (!name.trim()) {
			name = suggestNameFromJob(job);
		}
		pickedColor = true;
		step = 2;
		requestAnimationFrame(() => nameInput?.focus());
	}

	function pickSuggestion(item: (typeof suggestions)[number]) {
		job = item.job;
		name = item.name;
		templateSoul = item.soul ?? '';
		selectedTemplateKey = item.key;
		if (item.shape) shape = item.shape;
		if (item.tone) tone = item.tone;
		errorText = null;
	}

	function resetForm() {
		job = '';
		name = '';
		templateSoul = '';
		selectedTemplateKey = undefined;
		shape = 'clover4';
		tone = 'glow';
		pickedColor = false;
		step = 1;
		errorText = null;
	}

	function close() {
		if (busy) return;
		open = false;
		resetForm();
		onclose();
	}

	async function createAgent() {
		if (busy || !name.trim() || !job.trim()) return;
		busy = true;
		errorText = null;
		const response = await fetch('/crew', {
			method: 'POST',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({
				...(selectedTemplateKey ? { template: selectedTemplateKey } : {}),
				name: name.trim(),
				role: job.trim(),
				soul: templateSoul.trim() || job.trim(),
				shape,
				tone,
				motion: activeMotion,
			}),
		}).catch(() => null);
		busy = false;
		if (!response) {
			errorText = "Couldn't reach Nomi right now. Check your connection and try again.";
			return;
		}
		const payload = (await response.json().catch(() => null)) as { name?: string; error?: string } | null;
		if (!response.ok) {
			errorText = payload?.error ?? "Couldn't create that crew right now. Please try again.";
			return;
		}
		const createdName = payload?.name ?? name.trim();
		await invalidate('app:shell');
		toasts.show({ kind: 'success', title: `${createdName} joined your crew` });
		open = false;
		resetForm();
		onclose();
		void goto(`/chat/new?agent=${encodeURIComponent(createdName)}`);
	}

	function onkeydown(event: KeyboardEvent) {
		if (!open) return;
		if (event.key === 'Escape') {
			event.preventDefault();
			close();
		}
	}
</script>

<svelte:window {onkeydown} />

{#if open}
	<div class="nad-backdrop" role="presentation" onclick={close}>
		<div
			class="nad-dialog"
			role="dialog"
			aria-modal="true"
			aria-labelledby="nad-title"
			tabindex="-1"
			onclick={(event) => event.stopPropagation()}
			onkeydown={(event) => event.stopPropagation()}
		>
			<button type="button" class="nad-close" aria-label="Close" onclick={close}>
				<Icon icon={X} size={16} />
			</button>

			<div class="nad-stage">
				<div class="nad-preview">
					<div class="nad-mascot">
						<Mascot agent="nomi" {shape} tone={previewTone} size={96} live mood={busy ? 'thinking' : 'idle'} />
					</div>
					<p class="nad-preview-name">{previewName}</p>
					{#if showPreviewRole}
						<p class="nad-preview-role">{job.trim()}</p>
					{/if}
					<div class="nad-steps" aria-hidden="true">
						<span class="nad-step-bar" data-active={step === 1}></span>
						<span class="nad-step-bar" data-active={step === 2}></span>
					</div>
				</div>

				<div class="nad-body" data-step={step}>
					{#if step === 1}
						<div class="nad-step-center">
							<h2 id="nad-title" class="nad-title">What’s the job?</h2>
							<textarea
								bind:this={jobInput}
								bind:value={job}
								oninput={() => {
									selectedTemplateKey = undefined;
									templateSoul = '';
								}}
								rows="4"
								placeholder="Describe what this crew should help you with…"
								class="nad-textarea outline-none"
								onkeydown={(event) => {
									if (event.key === 'Enter' && !event.shiftKey && !event.isComposing) {
										event.preventDefault();
										goNext();
									}
								}}
							></textarea>

							<div class="nad-pills">
								{#each suggestions as item (item.name)}
									{@const active = job.trim().toLowerCase() === item.job.trim().toLowerCase()}
									<button
										type="button"
										class="nad-pill"
										data-active={active}
										onclick={() => pickSuggestion(item)}
									>
										{item.key ? item.name : item.job.split(' and ')[0]}
									</button>
								{/each}
							</div>
						</div>

						<div class="nad-footer">
							<button type="button" class="nad-primary" disabled={!job.trim()} onclick={goNext}>
								<span>Next</span>
							</button>
						</div>
					{:else}
						<h2 id="nad-title" class="nad-title">Give it a name and a look</h2>

						<input
							bind:this={nameInput}
							bind:value={name}
							type="text"
							maxlength="32"
							aria-label="Name"
							placeholder="e.g. Invoice Chaser"
							class="nad-input outline-none"
							onkeydown={(event) => {
								if (event.key === 'Enter') {
									event.preventDefault();
									void createAgent();
								}
							}}
						/>

						<div class="nad-colors" role="radiogroup" aria-label="Crew color">
							{#each COLOR_OPTIONS as col (col.id)}
								<button
									type="button"
									role="radio"
									aria-checked={tone === col.id}
									aria-label={col.label}
									title={col.label}
									class="nad-color-btn"
									data-active={tone === col.id}
									onclick={() => {
										tone = col.id;
										pickedColor = true;
									}}
								>
									<span class="nad-color-mascot">
										<Mascot agent="nomi" {shape} tone={col.id} size={32} live={false} />
									</span>
								</button>
							{/each}
						</div>

						<div class="nad-shapes-scroll" data-nv-scroll>
							<div class="nad-shapes-grid" role="radiogroup" aria-label="Crew shape">
								{#each SHAPE_OPTIONS as opt (opt.id)}
									<button
										type="button"
										role="radio"
										aria-checked={shape === opt.id}
										aria-label={opt.label}
										class="nad-shape-card"
										data-active={shape === opt.id}
										onclick={() => (shape = opt.id)}
									>
										<span class="nad-shape-preview">
											<Mascot agent="nomi" shape={opt.id} {tone} size={32} live={false} />
										</span>
										<span class="nad-shape-label">{opt.label}</span>
									</button>
								{/each}
							</div>
						</div>

						{#if errorText}
							<p class="nad-error" role="alert">{errorText}</p>
						{/if}

						<div class="nad-footer nad-footer-two">
							<button type="button" class="nad-back" disabled={busy} onclick={() => (step = 1)}>
								Back
							</button>
							<button
								type="button"
								class="nad-primary"
								disabled={busy || !name.trim() || !job.trim()}
								onclick={() => void createAgent()}
							>
								{#if busy}
									<span>Creating…</span>
								{:else}
									<Icon icon={Check} size={15} />
									<span>Make it</span>
								{/if}
							</button>
						</div>
					{/if}
				</div>
			</div>
		</div>
	</div>
{/if}

<style>
	.nad-backdrop {
		position: fixed;
		inset: 0;
		z-index: 90;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 16px;
		background: color-mix(in oklab, var(--nv-bg) 62%, transparent);
		backdrop-filter: blur(8px);
	}

	.nad-dialog {
		position: relative;
		width: 100%;
		max-width: 800px;
		max-height: calc(100dvh - 32px);
		border-radius: 24px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-shadow-lg, 0 24px 64px rgba(0, 0, 0, 0.24));
		overflow: hidden;
		container-type: inline-size;
		animation: nad-in var(--nv-dur-base, 180ms) var(--nv-ease-out, cubic-bezier(0.22, 1, 0.36, 1));
	}

	@keyframes nad-in {
		from {
			opacity: 0;
			transform: translateY(8px) scale(0.98);
		}
		to {
			opacity: 1;
			transform: translateY(0) scale(1);
		}
	}

	.nad-close {
		position: absolute;
		top: 14px;
		right: 14px;
		z-index: 2;
		width: 32px;
		height: 32px;
		border-radius: 999px;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		display: inline-flex;
		align-items: center;
		justify-content: center;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.nad-close:hover {
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.nad-stage {
		display: grid;
		grid-template-columns: 280px minmax(0, 1fr);
		min-height: 540px;
	}

	.nad-preview {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 14px;
		padding: 36px 28px;
		background: var(--nv-rail);
		border-right: 1px solid var(--nv-border);
		text-align: center;
	}

	.nad-mascot {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 128px;
		height: 128px;
		transform: scale(1.22);
		transform-origin: center;
	}

	.nad-preview-name {
		margin: 0;
		font-size: 18px;
		font-weight: 600;
		letter-spacing: -0.02em;
		color: var(--nv-text);
		max-width: 100%;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.nad-preview-role {
		margin: 0;
		font-size: 12.5px;
		line-height: 1.45;
		color: var(--nv-text-3);
		display: -webkit-box;
		-webkit-line-clamp: 3;
		line-clamp: 3;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}

	.nad-steps {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		margin-top: 6px;
	}

	.nad-step-bar {
		width: 24px;
		height: 3.5px;
		border-radius: 999px;
		background: var(--nv-border-strong);
		transition: background var(--nv-dur-fast) ease;
	}

	.nad-step-bar[data-active='true'] {
		background: var(--nv-text);
	}

	.nad-body {
		display: flex;
		flex-direction: column;
		gap: 14px;
		padding: 32px 28px 24px;
		min-width: 0;
	}

	.nad-body[data-step='1'] {
		display: grid;
		grid-template-rows: 1fr auto 1fr;
		gap: 0;
	}

	.nad-step-center {
		grid-row: 2;
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	.nad-body[data-step='1'] .nad-footer {
		grid-row: 3;
		align-self: end;
		margin-top: 0;
	}

	.nad-title {
		margin: 0;
		font-size: 23px;
		font-weight: 600;
		letter-spacing: -0.025em;
		color: var(--nv-text);
		padding-right: 26px;
	}

	.nad-textarea,
	.nad-input {
		width: 100%;
		border-radius: 14px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		padding: 12px 14px;
		font-size: 14px;
		line-height: 1.5;
		color: var(--nv-text);
		font-family: inherit;
		resize: none;
		transition: border-color var(--nv-dur-fast) ease;
	}

	.nad-textarea:focus,
	.nad-input:focus {
		border-color: var(--nv-border-strong);
	}

	.nad-textarea::placeholder,
	.nad-input::placeholder {
		color: var(--nv-text-3);
	}

	.nad-pills {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	.nad-pill {
		padding: 7px 13px;
		border-radius: 999px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	.nad-pill:hover {
		background: var(--nv-surface-2);
		color: var(--nv-text);
		border-color: var(--nv-border-strong);
	}

	.nad-pill[data-active='true'] {
		background: var(--nv-accent-soft);
		border-color: color-mix(in oklab, var(--nv-accent) 45%, var(--nv-border));
		color: var(--nv-accent-text);
	}

	.nad-colors {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px;
	}

	.nad-color-btn {
		width: 40px;
		height: 40px;
		border-radius: 999px;
		border: 1.5px solid transparent;
		background: transparent;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		cursor: pointer;
		transition: border-color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease, box-shadow var(--nv-dur-fast) ease;
	}

	.nad-color-mascot {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		transform: scale(0.82);
	}

	.nad-color-btn:hover {
		background: var(--nv-surface-2);
	}

	.nad-color-btn[data-active='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
		box-shadow: 0 0 0 2px color-mix(in oklab, var(--nv-accent) 18%, transparent);
	}

	.nad-color-btn:active {
		transform: scale(0.92);
	}

	.nad-shapes-scroll {
		padding: 2px;
		margin: -2px;
	}

	.nad-shapes-grid {
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		gap: 9px;
	}

	.nad-shape-card {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 7px;
		padding: 13px 6px 10px;
		border-radius: 14px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-2);
		cursor: pointer;
		transition: border-color var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, box-shadow var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	.nad-shape-card:hover {
		border-color: var(--nv-border-strong);
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.nad-shape-card[data-active='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		box-shadow: 0 0 0 1px color-mix(in oklab, var(--nv-accent) 32%, transparent);
	}

	.nad-shape-card:active {
		transform: scale(0.96);
	}

	.nad-shape-preview {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		height: 40px;
		transform: scale(1.16);
	}

	.nad-shape-label {
		font-size: 12px;
		font-weight: 500;
		line-height: 1.2;
		white-space: nowrap;
	}

	.nad-error {
		margin: 0;
		padding: 9px 12px;
		border-radius: 10px;
		background: var(--nv-danger-soft);
		color: var(--nv-danger);
		font-size: 13px;
		line-height: 1.4;
	}

	.nad-footer {
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
		margin-top: auto;
		padding-top: 6px;
	}

	.nad-footer-two {
		justify-content: space-between;
	}

	.nad-back {
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 13.5px;
		font-weight: 500;
		padding: 8px 12px;
		border-radius: 999px;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.nad-back:hover:not(:disabled) {
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.nad-primary {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		min-height: 40px;
		padding: 0 20px;
		border-radius: 999px;
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 13.5px;
		font-weight: 600;
		cursor: pointer;
		transition: opacity var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	.nad-primary:hover:not(:disabled) {
		opacity: 0.92;
	}

	.nad-primary:disabled {
		opacity: 0.4;
		cursor: default;
	}

	.nad-primary:active:not(:disabled) {
		transform: scale(0.97);
	}

	@container (max-width: 560px) {
		.nad-stage {
			grid-template-columns: 1fr;
			min-height: 0;
		}

		.nad-preview {
			flex-direction: row;
			justify-content: flex-start;
			text-align: left;
			padding: 16px 48px 16px 18px;
			border-right: 0;
			border-bottom: 1px solid var(--nv-border);
			gap: 12px;
		}

		.nad-mascot {
			width: 48px;
			height: 48px;
			transform: scale(0.5);
			transform-origin: center;
			flex-shrink: 0;
		}

		.nad-preview-role,
		.nad-steps {
			display: none;
		}

		.nad-body {
			padding: 20px 18px 18px;
		}

		.nad-body[data-step='1'] {
			display: flex;
			gap: 14px;
		}

		.nad-step-center {
			margin: 0;
		}

		.nad-shapes-scroll {
			max-height: 240px;
			overflow-y: auto;
		}

		.nad-shapes-grid {
			grid-template-columns: repeat(3, minmax(0, 1fr));
		}

		.nad-footer {
			display: grid;
			grid-template-columns: 1fr;
		}

		.nad-footer-two {
			grid-template-columns: auto 1fr;
		}

		.nad-primary {
			width: 100%;
			min-height: 44px;
		}
	}
</style>
