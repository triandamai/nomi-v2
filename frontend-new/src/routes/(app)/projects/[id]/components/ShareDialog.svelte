<script lang="ts">
	import { untrack } from 'svelte';
	import { Check, Copy, Send } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { m } from '$lib/paraglide/messages';
	import { qrCode, qrPath } from '$lib/projects/qr';
	import type { ClosedBy, MadeLink, TryLink } from '$lib/projects/share';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';

	type Props = {
		open: boolean;
		name: string;
		closedBy: ClosedBy | null;
		make: () => Promise<MadeLink>;
		turnOff: (id: string) => Promise<boolean>;
		language: string;
		timeZone?: string;
		touch: boolean;
		onhelp: () => void;
		onclose: () => void;
	};
	let { open = $bindable(false), name, closedBy, make, turnOff, language, timeZone, touch, onhelp, onclose }: Props = $props();

	type Ended = 'off' | 'reports' | 'staff' | 'not_available' | 'failed';
	const WHY: Record<Ended, () => string> = {
		off: () => m.share_try_off_done(),
		reports: () => m.share_try_reported(),
		staff: () => m.share_try_staff(),
		not_available: () => m.share_try_not_yet(),
		failed: () => m.share_try_failed(),
	};
	const COPIED_FOR_MS = 2000;
	const QUIET_EDGE = 2;

	let link = $state.raw<TryLink | null>(null);
	let ended = $state<Ended | null>(null);
	let copied = $state(false);
	let byHand = $state(false);
	let asking = $state(false);
	let stillOn = $state(false);
	let field = $state<HTMLInputElement>();
	let timer: ReturnType<typeof setTimeout> | undefined;

	const code = $derived(link && !touch ? qrCode(link.url) : null);
	const until = $derived(link ? new Intl.DateTimeFormat(language, { day: 'numeric', month: 'long', hour: '2-digit', minute: '2-digit', hourCycle: 'h23', timeZone }).format(new Date(link.expires_at)) : '');
	const canSend = $derived(touch && typeof navigator !== 'undefined' && 'share' in navigator);

	async function start() {
		[link, ended, byHand, asking, stillOn, copied] = [null, null, false, false, false, false];
		const made = await make();
		if ('refused' in made) return void (ended = made.refused === 'closed_by_staff' ? 'staff' : made.refused);
		link = made.link;
		if (canSend) await send();
		else await copy({ asked: false });
	}

	$effect(() => {
		if (!open) return;
		untrack(() => {
			if (closedBy) [link, ended] = [null, closedBy];
			else void start();
		});
		return () => clearTimeout(timer);
	});

	async function copy({ asked }: { asked: boolean }) {
		if (!link) return;
		try {
			await navigator.clipboard.writeText(link.url);
		} catch {
			copied = false;
			byHand = asked;
			if (asked) field?.select();
			return;
		}
		[copied, byHand] = [true, false];
		clearTimeout(timer);
		timer = setTimeout(() => (copied = false), COPIED_FOR_MS);
	}

	const send = () => (link ? navigator.share({ title: name, url: link.url }).catch(() => undefined) : undefined);

	async function off() {
		if (!link) return;
		stillOn = !(await turnOff(link.id));
		if (stillOn) return;
		[link, ended, asking] = [null, 'off', false];
	}
</script>

<Dialog bind:open title={m.share_try_title()} subtitle={m.share_try_note()} size="md" {onclose}>
	{#if ended}
		<div class="sd-ended">
			<p role="status">{WHY[ended]()}</p>
			{#if ended === 'staff'}
				<Button variant="secondary" href="/settings/help" onclick={onhelp}>{m.note_help()}</Button>
			{:else if ended !== 'not_available'}
				<Button variant="primary" onclick={() => void start()}>{ended === 'failed' ? m.regen_again() : m.share_try_new()}</Button>
			{/if}
		</div>
	{:else if !link}
		<div class="sd-body" role="status" aria-label={m.share_try_making()}>
			<Skeleton height="44px" />
			<Skeleton height="120px" />
		</div>
	{:else}
		<div class="sd-body">
			<div class="sd-link">
				<input bind:this={field} class="sd-field" readonly aria-label={m.share_try_link()} value={link.url} onfocus={(event) => event.currentTarget.select()} />
				<div class="sd-actions">
					{#if canSend}
						<Button variant="primary" onclick={() => void send()}><Icon icon={Send} size={14} /><span>{m.share_try_send()}</span></Button>
					{/if}
					<Button variant={canSend ? 'secondary' : 'primary'} onclick={() => void copy({ asked: true })}>
						<Icon icon={copied ? Check : Copy} size={14} /><span>{copied ? m.share_try_copied() : m.share_try_copy()}</span>
					</Button>
				</div>
			</div>
			{#if byHand}<p class="sd-note" role="status">{m.share_try_by_hand()}</p>{/if}

			<div class="sd-about">
				<dl class="sd-facts">
					<div><dt>{m.share_try_who()}</dt><dd>{m.share_try_anyone()}</dd></div>
					<div><dt>{m.share_try_until()}</dt><dd>{until}</dd></div>
					<div><dt>{m.share_try_what()}</dt><dd>{m.share_try_latest()}</dd></div>
				</dl>
				{#if code}
					<figure class="sd-phone">
						<svg data-qr viewBox="{-QUIET_EDGE} {-QUIET_EDGE} {code.length + QUIET_EDGE * 2} {code.length + QUIET_EDGE * 2}" role="img" aria-label={m.share_try_phone()} shape-rendering="crispEdges"><path d={qrPath(code)} /></svg>
						<figcaption><strong>{m.share_try_phone()}</strong>{m.share_try_scan()}</figcaption>
					</figure>
				{/if}
			</div>

			<div class="sd-off">
				{#if asking}
					<p class="sd-note">{stillOn ? m.share_try_off_failed() : m.share_try_off_ask()}</p>
					<div class="sd-actions">
						<Button variant="danger" onclick={() => void off()}>{m.share_try_off_go()}</Button>
						<Button variant="ghost" onclick={() => ([asking, stillOn] = [false, false])}>{m.action_cancel()}</Button>
					</div>
				{:else}
					<Button variant="ghost" onclick={() => (asking = true)}>{m.share_try_off()}</Button>
				{/if}
			</div>
		</div>
	{/if}
</Dialog>

<style>
	.sd-body {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.sd-link {
		display: flex;
		gap: 8px;
	}

	.sd-field {
		min-width: 0;
		height: 34px;
		flex: 1;
		padding: 0 12px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-sm);
		background: var(--nv-surface);
		color: var(--nv-text);
		font: inherit;
		font-size: 14px;
		text-overflow: ellipsis;
	}

	.sd-field:focus-visible {
		border-color: var(--nv-accent);
		outline: none;
		box-shadow: 0 0 0 3px var(--nv-accent-soft);
	}

	.sd-actions {
		display: flex;
		flex-shrink: 0;
		gap: 8px;
	}

	.sd-note {
		margin: 0;
		font-size: 14px;
		line-height: 1.5;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.sd-about {
		display: flex;
		align-items: center;
		gap: 24px;
		padding-block: 4px;
	}

	.sd-facts {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 12px;
		margin: 0;
	}

	.sd-facts dt {
		font-size: 12px;
		line-height: 1.5;
		color: var(--nv-text-3);
	}

	.sd-facts dd {
		margin: 0;
		font-size: 14px;
		line-height: 1.45;
		color: var(--nv-text);
		text-wrap: pretty;
	}

	.sd-phone {
		display: flex;
		width: 132px;
		flex-shrink: 0;
		flex-direction: column;
		gap: 8px;
		margin: 0;
	}

	.sd-phone svg {
		display: block;
		width: 132px;
		height: 132px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-sm);
		background: #fff;
	}

	.sd-phone path {
		fill: #111;
	}

	.sd-phone figcaption {
		display: flex;
		flex-direction: column;
		font-size: 12px;
		line-height: 1.45;
		color: var(--nv-text-3);
	}

	.sd-phone strong {
		font-weight: 500;
		color: var(--nv-text);
	}

	.sd-off {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding-top: 12px;
		border-top: 1px solid var(--nv-border);
	}

	.sd-ended {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
	}

	.sd-ended p {
		margin: 0;
		font-size: 14px;
		line-height: 1.5;
		color: var(--nv-text);
		text-wrap: pretty;
	}

	@media (max-width: 640px), (pointer: coarse) {
		.sd-body :global(button),
		.sd-ended :global(button),
		.sd-ended :global(a) {
			min-height: 44px;
		}
	}

	@media (max-width: 640px) {
		.sd-link,
		.sd-actions,
		.sd-off,
		.sd-ended {
			flex-direction: column;
			align-items: stretch;
		}

		.sd-field {
			height: 44px;
			flex: none;
			font-size: 16px;
		}
	}
</style>
