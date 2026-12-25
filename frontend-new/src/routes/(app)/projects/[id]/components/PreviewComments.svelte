<script lang="ts">
	import { CheckCircle2, RotateCcw, Trash2, X } from '@lucide/svelte';
	import { clock } from '$lib/clock';
	import { ago } from '$lib/adapters/time';
	import { commentThreads, type CommentPin, type CommentThread, type NewComment, type PreviewComment } from '$lib/canvas/comments';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { m } from '$lib/paraglide/messages';
	import Button from '$lib/ui/primitives/Button.svelte';

	type Props = {
		comments: PreviewComment[];
		page: string;
		placing: boolean;
		catchClicks: boolean;
		loading?: boolean;
		error?: string | null;
		pin: CommentPin | null;
		selected: string | null;
		onselect: (id: string | null) => void;
		onpin: (pin: CommentPin | null) => void;
		oncreate: (comment: NewComment) => Promise<boolean>;
		onstatus: (id: string, status: 'open' | 'resolved') => Promise<void>;
		ondelete: (id: string) => Promise<void>;
		onask: (thread: CommentThread) => void;
		onretry: () => void;
	};

	let { comments, page, placing, catchClicks, loading = false, error = null, pin, selected, onselect, onpin, oncreate, onstatus, ondelete, onask, onretry }: Props = $props();

	const time = clock();
	let showDone = $state(false);
	let draft = $state('');
	let reply = $state('');
	let busy = $state(false);

	const threads = $derived(commentThreads(comments, page));
	const shown = $derived(showDone ? threads : threads.filter((thread) => thread.root.status === 'open' || thread.root.id === selected));
	const done = $derived(threads.filter((thread) => thread.root.status === 'resolved').length);
	const open = $derived(threads.find((thread) => thread.root.id === selected) ?? null);
	const spot = $derived(pin ?? (open ? { x: open.root.x_pct ?? 50, y: open.root.y_pct ?? 50 } : null));

	function placePin(event: MouseEvent) {
		const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
		const [x, y] = event.detail === 0 ? [50, 50] : [((event.clientX - box.left) / box.width) * 100, ((event.clientY - box.top) / box.height) * 100];
		onselect(null);
		onpin({ page, x, y, selector: null, designId: null });
	}

	async function work(task: () => Promise<unknown>) {
		if (busy) return;
		busy = true;
		await task().finally(() => (busy = false));
	}

	const sendNew = () =>
		work(async () => {
			if (!pin || !draft.trim()) return;
			const saved = await oncreate({ route_path: pin.page, selector: pin.selector ?? undefined, design_id: pin.designId ?? undefined, x_pct: pin.x, y_pct: pin.y, body: draft.trim() });
			if (!saved) return;
			draft = '';
			onpin(null);
		});

	const sendReply = () =>
		work(async () => {
			if (!open || !reply.trim()) return;
			if (await oncreate({ parent_id: open.root.id, route_path: open.root.route_path ?? page, body: reply.trim() })) reply = '';
		});

	function close() {
		onpin(null);
		onselect(null);
	}

	function handleCardKey(event: KeyboardEvent) {
		if (event.key !== 'Escape') return;
		event.stopPropagation();
		close();
	}

	const focusFirst = (field: HTMLElement) => field.focus();
</script>

<div class="pc">
	{#if placing && catchClicks}
		<button type="button" class="pc-surface" aria-label={m.canvas_comment_hint()} onclick={placePin}></button>
	{/if}

	<div class="pc-top">
		{#if loading}
			<p class="pc-note" role="status">{m.canvas_comment_loading()}</p>
		{:else if error}
			<div class="pc-note" role="alert">
				<span>{error}</span>
				<Button size="sm" onclick={onretry}>{m.action_retry()}</Button>
			</div>
		{:else if placing && !spot && shown.length === 0}
			<p class="pc-note" role="status">{m.canvas_comment_hint()}</p>
		{/if}
		{#if placing && done > 0}
			<Button size="sm" onclick={() => (showDone = !showDone)}>{showDone ? m.canvas_comment_resolved_hide() : m.canvas_comment_resolved_show({ count: done })}</Button>
		{/if}
	</div>

	{#each shown as { number, root } (root.id)}
		<button
			type="button"
			class="pc-pin"
			data-done={root.status === 'resolved' ? '' : undefined}
			aria-expanded={root.id === selected}
			aria-label={root.status === 'resolved' ? m.canvas_comment_pin_done({ number }) : m.canvas_comment_pin({ number })}
			style:left="{root.x_pct ?? 50}%"
			style:top="{root.y_pct ?? 50}%"
			onclick={() => {
				onpin(null);
				onselect(root.id === selected ? null : root.id);
			}}
		>
			{number}
		</button>
	{/each}
	{#if pin}<span class="pc-pin pc-pin-new" style:left="{pin.x}%" style:top="{pin.y}%" aria-hidden="true"></span>{/if}

	{#if spot}
		<div class="pc-place" data-above={spot.y > 50 ? '' : undefined} style:--x="{spot.x}%" style:--y="{spot.y}%" onkeydown={handleCardKey} role="presentation">
			{#if pin}
				<form
					class="pc-card"
					onsubmit={(event) => {
						event.preventDefault();
						void sendNew();
					}}
				>
					<textarea class="pc-field" rows="3" maxlength="2000" placeholder={m.canvas_comment_write()} aria-label={m.canvas_comment_field()} bind:value={draft} use:focusFirst></textarea>
					<div class="pc-actions">
						<Button size="sm" variant="ghost" onclick={close}>{m.action_cancel()}</Button>
						<Button size="sm" variant="primary" type="submit" loading={busy} disabled={!draft.trim()}>{m.canvas_comment_send()}</Button>
					</div>
				</form>
			{:else if open}
				{@const resolved = open.root.status === 'resolved'}
				<section class="pc-card" aria-label={m.canvas_comment_pin({ number: open.number })}>
					<div class="pc-head">
						<p class="pc-who">
							<span class="pc-name">{open.root.author_name || m.canvas_comment_teammate()}</span>
							<span>{ago(open.root.created_at, time.now, time.timeZone)}</span>
						</p>
						<Button size="sm" variant="ghost" iconOnly disabled={busy} ariaLabel={resolved ? m.canvas_comment_reopen() : m.canvas_comment_resolve()} onclick={() => void work(() => onstatus(open.root.id, resolved ? 'open' : 'resolved'))}>
							<Icon icon={resolved ? RotateCcw : CheckCircle2} size={14} />
						</Button>
						<Button size="sm" variant="ghost" iconOnly disabled={busy} ariaLabel={m.canvas_comment_delete()} onclick={() => void work(() => ondelete(open.root.id))}>
							<Icon icon={Trash2} size={14} />
						</Button>
						<Button size="sm" variant="ghost" iconOnly ariaLabel={m.action_close()} onclick={close}>
							<Icon icon={X} size={14} />
						</Button>
					</div>
					<div class="pc-talk">
						<p class="pc-text">{open.root.body}</p>
						{#each open.replies as answer (answer.id)}
							<div>
								<p class="pc-who">
									<span class="pc-name">{answer.author_name || m.canvas_comment_teammate()}</span>
									<span>{ago(answer.created_at, time.now, time.timeZone)}</span>
								</p>
								<p class="pc-text">{answer.body}</p>
							</div>
						{/each}
					</div>
					<form
						class="pc-reply"
						onsubmit={(event) => {
							event.preventDefault();
							void sendReply();
						}}
					>
						<input class="pc-field" type="text" maxlength="2000" placeholder={m.canvas_comment_reply()} aria-label={m.canvas_comment_reply()} bind:value={reply} />
						{#if reply.trim()}
							<Button size="sm" type="submit" loading={busy}>{m.canvas_comment_send()}</Button>
						{:else}
							<Button size="sm" variant="primary" onclick={() => onask(open)}>{m.canvas_ask_koda()}</Button>
						{/if}
					</form>
				</section>
			{/if}
		</div>
	{/if}
</div>

<style>
	.pc {
		container-type: size;
		position: absolute;
		inset: 0;
		z-index: 15;
		overflow: hidden;
		pointer-events: none;
	}

	.pc-surface {
		position: absolute;
		inset: 0;
		padding: 0;
		border: 0;
		background: transparent;
		cursor: crosshair;
		pointer-events: auto;
	}

	.pc-surface:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: -2px;
	}

	.pc-top {
		position: absolute;
		top: 12px;
		right: 12px;
		left: 12px;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: center;
		gap: 8px;
	}

	.pc-top > :global(*) {
		pointer-events: auto;
	}

	.pc-note {
		display: flex;
		align-items: center;
		gap: 8px;
		margin: 0;
		padding: 8px 12px;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-md);
		background: var(--nv-elevated);
		box-shadow: var(--nv-shadow-card);
		color: var(--nv-text-2);
		font-size: var(--nv-text-control);
		line-height: 1.4;
	}

	.pc-pin {
		position: absolute;
		display: grid;
		width: 28px;
		height: 28px;
		place-items: center;
		margin: -28px 0 0;
		padding: 0;
		border: 2px solid var(--nv-elevated);
		border-radius: var(--nv-r-pill) var(--nv-r-pill) var(--nv-r-pill) 2px;
		background: var(--nv-accent);
		box-shadow: var(--nv-shadow-card);
		color: var(--nv-accent-ink);
		font: inherit;
		font-size: var(--nv-text-meta);
		font-weight: 500;
		font-variant-numeric: tabular-nums;
		cursor: pointer;
		pointer-events: auto;
		touch-action: manipulation;
	}

	.pc-pin::after {
		position: absolute;
		inset: -8px;
		content: '';
	}

	.pc-pin:focus-visible {
		outline: 2px solid var(--nv-text);
		outline-offset: 1px;
	}

	.pc-pin[data-done] {
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
	}

	.pc-pin-new {
		pointer-events: none;
	}

	.pc-place {
		position: absolute;
		top: calc(var(--y) + 12px);
		left: clamp(12px, calc(var(--x) - 24px), calc(100% - 332px));
		width: 320px;
	}

	.pc-place[data-above] {
		top: auto;
		bottom: calc(100% - var(--y) + 40px);
	}

	.pc-card {
		display: flex;
		max-height: calc(50cqh - 24px);
		flex-direction: column;
		gap: 8px;
		padding: 12px;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-lg);
		background: var(--nv-elevated);
		box-shadow: var(--nv-shadow-float);
		pointer-events: auto;
	}

	.pc-head {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		margin: -4px -4px 0 0;
	}

	.pc-who {
		display: flex;
		min-width: 0;
		flex: 1;
		gap: 8px;
		margin: 0;
		color: var(--nv-text-3);
		font-size: var(--nv-text-meta);
		line-height: 1.4;
		white-space: nowrap;
	}

	.pc-name {
		overflow: hidden;
		color: var(--nv-text-2);
		font-weight: 500;
		text-overflow: ellipsis;
	}

	.pc-talk {
		display: flex;
		min-height: 0;
		flex-direction: column;
		gap: 12px;
		overflow-y: auto;
		overscroll-behavior: contain;
	}

	.pc-text {
		margin: 0;
		color: var(--nv-text);
		font-size: var(--nv-text-body);
		line-height: 1.45;
		overflow-wrap: anywhere;
		white-space: pre-wrap;
	}

	.pc-field {
		width: 100%;
		min-width: 0;
		flex: 1;
		box-sizing: border-box;
		padding: 6px 10px;
		border: 1px solid var(--nv-input-border);
		border-radius: var(--nv-r-sm);
		background: var(--nv-surface);
		color: var(--nv-text);
		font: inherit;
		font-size: var(--nv-text-body);
		line-height: 1.45;
		resize: none;
	}

	.pc-field::placeholder {
		color: var(--nv-text-3);
	}

	.pc-field:focus-visible {
		border-color: var(--nv-accent);
		outline: none;
	}

	.pc-actions,
	.pc-reply {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
	}

	.pc-actions {
		justify-content: flex-end;
	}

	@container (max-width: 480px) {
		.pc-place,
		.pc-place[data-above] {
			top: auto;
			right: 8px;
			bottom: 8px;
			left: 8px;
			width: auto;
		}
	}

	@media (max-width: 768px), (pointer: coarse) {
		.pc-field {
			min-height: 44px;
			font-size: 16px;
		}

		.pc-card :global(.nv-btn),
		.pc-top :global(.nv-btn) {
			min-width: 44px;
			min-height: 44px;
		}
	}
</style>
