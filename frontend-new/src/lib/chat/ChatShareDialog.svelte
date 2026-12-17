<script lang="ts">
	import { Check, ChevronDown, Copy, Hourglass, Link2 } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Switch from '$lib/ui/primitives/Switch.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';

	export type ShareSettings = {
		scope: 'reply' | 'chat';
		mask: boolean;
		anyone: boolean;
		files_open?: boolean;
	};

	type Props = {
		open: boolean;
		canReply?: boolean;
		hasFiles?: boolean;
		phone?: boolean;
		preview: { agent: CrewId; name: string; time: string; excerpt: string };
		chatMessages: number;
		url: string;
		expiry: string;
		settings: ShareSettings;
		onchange: (next: ShareSettings) => void;
		onexpiry: () => void;
		oncopy: () => void;
		onclose: () => void;
	};

	let {
		open = $bindable(false),
		canReply = true,
		hasFiles = false,
		phone = false,
		preview,
		chatMessages,
		url,
		expiry,
		settings,
		onchange,
		onexpiry,
		oncopy,
		onclose,
	}: Props = $props();

	let copied = $state(false);
	let copyTimer: ReturnType<typeof setTimeout> | undefined;

	const scopeOptions = $derived([
		{ value: 'reply', label: m.share_reply() },
		{ value: 'chat', label: `${m.share_chat()} · ${m.share_msgs({ count: String(chatMessages) })}` },
	]);

	function handleCopy() {
		oncopy();
		copied = true;
		clearTimeout(copyTimer);
		copyTimer = setTimeout(() => (copied = false), 1800);
	}
</script>

<Dialog bind:open title={m.share_title()} size="md" {onclose}>
	<div class="csd-root">
		{#if canReply}
			<Segmented
				options={scopeOptions}
				value={settings.scope}
				ariaLabel={m.share_title()}
				size="md"
				onchange={(next) => onchange({ ...settings, scope: next as 'reply' | 'chat' })}
			/>
		{:else}
			<div class="csd-scope-pill">
				<span>{m.share_chat()}</span>
				<span class="csd-scope-meta">{m.share_msgs({ count: String(chatMessages) })}</span>
			</div>
		{/if}

		<div class="csd-preview">
			<div class="csd-preview-head">
				<Mascot agent={preview.agent} size={20} live />
				<span class="csd-preview-name">{preview.name}</span>
				<span class="csd-preview-time">{preview.time}</span>
			</div>
			<p class="csd-preview-text">{preview.excerpt}</p>
		</div>

		<div class="csd-group">
			<div class="csd-row">
				<div class="csd-row-copy">
					<span class="csd-row-title">{m.share_mask()}</span>
					<span class="csd-row-sub">{m.share_mask_help()}</span>
				</div>
				<Switch
					checked={settings.mask}
					label={m.share_mask()}
					onchange={(mask) => onchange({ ...settings, mask, files_open: mask ? false : Boolean(settings.files_open) })}
				/>
			</div>

			{#if hasFiles}
				<div class="csd-row">
					<div class="csd-row-copy">
						<span class="csd-row-title">Include files</span>
						<span class="csd-row-sub">
							{settings.mask
								? 'Turn off Hide amounts and names to include files.'
								: 'Viewers can open and download files in this chat.'}
						</span>
					</div>
					<Switch
						checked={Boolean(settings.files_open) && !settings.mask}
						disabled={settings.mask}
						label="Include files"
						onchange={(files_open) => onchange({ ...settings, files_open: settings.mask ? false : files_open })}
					/>
				</div>
			{/if}

			<div class="csd-row">
				<div class="csd-row-copy">
					<span class="csd-row-title">{m.share_anyone()}</span>
					<span class="csd-row-sub">{phone ? m.share_anyone_help_phone() : m.share_anyone_help()}</span>
				</div>
				<Switch
					checked={settings.anyone}
					label={m.share_anyone()}
					onchange={(anyone) => onchange({ ...settings, anyone })}
				/>
			</div>

			<div class="csd-row">
				<div class="csd-row-copy">
					<span class="csd-row-title">{m.share_expires()}</span>
				</div>
				<button type="button" class="csd-expiry-btn" onclick={onexpiry}>
					<Icon icon={Hourglass} size={13} />
					<span>{expiry}</span>
					<Icon icon={ChevronDown} size={12} />
				</button>
			</div>
		</div>

		<div class="csd-link-row">
			<div class="csd-url-box" title={url}>
				<span class="csd-url-icon" aria-hidden="true"><Icon icon={Link2} size={14} /></span>
				<span class="csd-url-text">{url.replace(/^https?:\/\//, '')}</span>
			</div>
			<div class="csd-copy-wrap">
				<Button variant="primary" size="md" onclick={handleCopy}>
					<Icon icon={copied ? Check : Copy} size={14} />
					<span>{copied ? 'Copied' : m.share_copy()}</span>
				</Button>
			</div>
		</div>

		<p class="csd-footnote">{m.share_revoke()}</p>
	</div>
</Dialog>

<style>
	.csd-root {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	.csd-scope-pill {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		align-self: flex-start;
		padding: 6px 12px;
		border-radius: 999px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		font-size: 13px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.csd-scope-meta {
		font-weight: 500;
		color: var(--nv-text-3);
	}

	.csd-preview {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 13px 14px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
	}

	.csd-preview-head {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.csd-preview-name {
		font-size: 13px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.csd-preview-time {
		margin-inline-start: auto;
		font-size: 11.5px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.csd-preview-text {
		margin: 0;
		font-size: 13.5px;
		line-height: 1.5;
		color: var(--nv-text-2);
		display: -webkit-box;
		-webkit-line-clamp: 3;
		line-clamp: 3;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}

	.csd-group {
		display: flex;
		flex-direction: column;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		overflow: hidden;
	}

	.csd-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 14px;
		padding: 12px 14px;
	}

	.csd-row + .csd-row {
		border-top: 1px solid var(--nv-border);
	}

	.csd-row-copy {
		display: flex;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
	}

	.csd-row-title {
		font-size: 13.5px;
		font-weight: 500;
		color: var(--nv-text);
	}

	.csd-row-sub {
		font-size: 12px;
		line-height: 1.4;
		color: var(--nv-text-3);
	}

	.csd-expiry-btn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 32px;
		padding: 0 11px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
		flex-shrink: 0;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.csd-expiry-btn:hover {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.csd-link-row {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.csd-url-box {
		flex: 1 1 0;
		min-width: 0;
		min-height: 38px;
		padding: 0 12px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.csd-url-icon {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-text-3);
	}

	.csd-url-text {
		font-size: 12.5px;
		line-height: 1.3;
		font-family: var(--nv-font-mono);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.csd-copy-wrap {
		flex-shrink: 0;
	}

	.csd-footnote {
		margin: 0;
		font-size: 12px;
		color: var(--nv-text-3);
		line-height: 1.45;
	}

	@container (max-width: 360px) {
		.csd-link-row {
			flex-direction: column;
			align-items: stretch;
		}

		.csd-url-box {
			flex: none;
			min-height: 40px;
		}

		.csd-copy-wrap,
		.csd-copy-wrap :global(button) {
			width: 100%;
		}
	}
</style>
