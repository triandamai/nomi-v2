<script lang="ts">
	import { ArrowUpRight, CornerDownLeft, Cpu, EyeOff, Send, Settings2 } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';

	export type VisionGroup = { group: string; models: { key: string; label: string; meta: string }[] };
	type Props = {
		groups: VisionGroup[];
		hidden?: string;
		settingsHref: string;
		phone?: boolean;
		onpick: (key: string) => void;
		ontextonly: () => void;
		onclose: () => void;
	};
	let { groups, hidden, settingsHref, phone = false, onpick, ontextonly, onclose }: Props = $props();

	const empty = $derived(groups.every((group) => group.models.length === 0));
	let menu = $state<HTMLElement>();
	let sheetBody = $state<HTMLElement>();

	const items = () => [...(menu?.querySelectorAll<HTMLElement>('[role="menuitem"]') ?? [])];

	$effect(() => {
		if (!phone) {
			items()[0]?.focus();
		} else if (sheetBody) {
			const body = sheetBody;
			requestAnimationFrame(() => body.querySelector<HTMLElement>('a, button')?.focus());
		}
	});

	function onkeydown(event: KeyboardEvent) {
		const list = items();
		const at = list.indexOf(document.activeElement as HTMLElement);
		const move = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: list.length - 1 }[event.key];
		if (move !== undefined) {
			event.preventDefault();
			list[(move + list.length) % list.length]?.focus();
		} else if (event.key === 'Escape') {
			event.preventDefault();
			event.stopPropagation();
			onclose();
		} else if (event.key === 'Tab') {
			onclose();
		}
	}
</script>

{#if phone}
	<Dialog
		open
		title={empty ? m.files_none_title() : m.files_switch_model()}
		subtitle={empty ? m.files_switch_model() : m.files_models_sheet_sub()}
		{onclose}
	>
		<div bind:this={sheetBody} class="cvm-sheet">
			{#if empty}
				{#if hidden}
					<p class="cvm-hidden">
						<span class="cvm-ic"><Icon icon={EyeOff} size={14} /></span>
						<span>{hidden}</span>
					</p>
				{/if}
				<a href={settingsHref} class="cvm-sheet-row">
					<span class="cvm-ic"><Icon icon={Settings2} size={18} /></span>
					<span class="cvm-sheet-label">{m.files_none_add()}</span>
					<span class="cvm-ic-muted"><Icon icon={ArrowUpRight} size={16} /></span>
				</a>
				<div class="cvm-sheet-cta">
					<Button variant="secondary" onclick={ontextonly}>{m.files_send_text_only()}</Button>
				</div>
			{:else}
				{#each groups as group (group.group)}
					{#each group.models as model (model.key)}
						<button type="button" class="cvm-sheet-row" onclick={() => onpick(model.key)}>
							<span class="cvm-ic"><Icon icon={Cpu} size={18} /></span>
							<span class="cvm-sheet-mono">{model.label}</span>
							<span class="cvm-meta">{model.meta}</span>
						</button>
					{/each}
				{/each}
				{#if hidden}
					<p class="cvm-hidden cvm-hidden-foot">
						<span class="cvm-ic"><Icon icon={EyeOff} size={14} /></span>
						<span>{hidden}</span>
					</p>
				{/if}
			{/if}
		</div>
	</Dialog>
{:else if empty}
	<div bind:this={menu} role="menu" tabindex="-1" aria-label={m.files_none_title()} class="cvm-menu cvm-menu-wide" {onkeydown}>
		<div class="cvm-empty-head">
			<p class="cvm-empty-title">{m.files_none_title()}</p>
			{#if hidden}
				<p class="cvm-hidden-inline">
					<Icon icon={EyeOff} size={12} />
					<span>{hidden}</span>
				</p>
			{/if}
		</div>
		<span class="cvm-div"></span>
		<a role="menuitem" href={settingsHref} class="cvm-row">
			<span class="cvm-ic"><Icon icon={Settings2} size={14} /></span>
			<span class="cvm-row-text">{m.files_none_add()}</span>
			<span class="cvm-ic-muted"><Icon icon={ArrowUpRight} size={14} /></span>
		</a>
		<span class="cvm-div"></span>
		<div class="cvm-empty-foot">
			<button role="menuitem" type="button" class="cvm-text-only" onclick={ontextonly}>
				<span>{m.files_send_text_only()}</span>
				<Icon icon={Send} size={13} />
			</button>
		</div>
	</div>
{:else}
	<div bind:this={menu} role="menu" tabindex="-1" aria-label={m.files_switch_model()} class="cvm-menu" {onkeydown}>
		{#each groups as group (group.group)}
			<p class="cvm-group">{group.group}</p>
			{#each group.models as model (model.key)}
				<button role="menuitem" type="button" class="cvm-model" onclick={() => onpick(model.key)}>
					<span class="cvm-ic"><Icon icon={Cpu} size={14} /></span>
					<span class="cvm-model-copy">
						<span class="cvm-model-name">{model.label}</span>
						<span class="cvm-meta">{model.meta}</span>
					</span>
					<span class="cvm-enter" aria-hidden="true"><Icon icon={CornerDownLeft} size={13} /></span>
				</button>
			{/each}
		{/each}
		<span class="cvm-div"></span>
		{#if hidden}
			<p class="cvm-hidden-row">
				<span class="cvm-ic"><Icon icon={EyeOff} size={13} /></span>
				<span class="cvm-meta">{hidden}</span>
			</p>
		{/if}
		<a role="menuitem" href={settingsHref} class="cvm-row cvm-row-muted">
			<span class="cvm-ic-muted"><Icon icon={Settings2} size={14} /></span>
			<span>{m.files_models_providers()}</span>
		</a>
	</div>
{/if}

<style>
	.cvm-menu {
		display: flex;
		width: min(320px, 100%);
		flex-direction: column;
		gap: 2px;
		padding: 6px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-elevated);
		color: var(--nv-text);
		box-shadow: var(--nv-shadow-float);
		outline: none;
	}

	.cvm-menu-wide {
		width: min(380px, 100%);
		padding: 0;
		gap: 0;
		overflow: hidden;
	}

	.cvm-group {
		margin: 0;
		padding: 6px 8px 2px;
		font-family: var(--nv-font-mono);
		font-size: 10.5px;
		font-weight: 600;
		letter-spacing: 0.04em;
		text-transform: uppercase;
		color: var(--nv-text-3);
	}

	.cvm-model {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		min-height: 40px;
		padding: 6px 8px;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text);
		text-align: left;
		cursor: pointer;
	}

	.cvm-model:hover,
	.cvm-model:focus-visible {
		background: var(--nv-surface-2);
		outline: none;
	}

	.cvm-model-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 1px;
	}

	.cvm-model-name {
		font-family: var(--nv-font-mono);
		font-size: 12.5px;
		color: var(--nv-text);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.cvm-meta {
		font-family: var(--nv-font-mono);
		font-size: 11px;
		color: var(--nv-text-3);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.cvm-enter {
		display: none;
		color: var(--nv-text-3);
		flex-shrink: 0;
	}

	.cvm-model:hover .cvm-enter,
	.cvm-model:focus-visible .cvm-enter {
		display: inline-flex;
	}

	.cvm-div {
		height: 1px;
		background: var(--nv-border);
		margin: 3px 0;
	}

	.cvm-menu-wide .cvm-div {
		margin: 0;
	}

	.cvm-empty-head {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 12px 14px 10px;
	}

	.cvm-empty-title {
		margin: 0;
		font-size: 13.5px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.cvm-hidden-inline {
		margin: 0;
		display: flex;
		align-items: center;
		gap: 6px;
		font-family: var(--nv-font-mono);
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.cvm-hidden-row {
		margin: 0;
		display: flex;
		align-items: center;
		gap: 8px;
		min-height: 30px;
		padding: 0 8px;
		color: var(--nv-text-3);
	}

	.cvm-row {
		display: flex;
		align-items: center;
		gap: 10px;
		min-height: 36px;
		padding: 0 12px;
		border-radius: var(--nv-r-sm);
		color: var(--nv-text);
		font-size: 13.5px;
		text-decoration: none;
	}

	.cvm-row:hover,
	.cvm-row:focus-visible {
		background: var(--nv-surface-2);
		outline: none;
	}

	.cvm-row-muted {
		min-height: 32px;
		padding: 0 8px;
		color: var(--nv-text-2);
	}

	.cvm-row-text {
		flex: 1;
		min-width: 0;
	}

	.cvm-empty-foot {
		padding: 8px 12px 10px;
	}

	.cvm-text-only {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		height: 32px;
		padding: 0 12px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border-strong);
		background: transparent;
		color: var(--nv-text);
		font-size: 13px;
		font-weight: 500;
		cursor: pointer;
	}

	.cvm-text-only:hover,
	.cvm-text-only:focus-visible {
		background: var(--nv-surface-2);
		outline: none;
	}

	.cvm-ic {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-text-2);
	}

	.cvm-ic-muted {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-text-3);
	}

	.cvm-sheet {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.cvm-sheet-row {
		display: flex;
		align-items: center;
		gap: 12px;
		width: 100%;
		min-height: 48px;
		padding: 10px 8px;
		border: 0;
		border-radius: var(--nv-r-md);
		background: transparent;
		color: var(--nv-text);
		text-align: left;
		text-decoration: none;
		cursor: pointer;
	}

	.cvm-sheet-row:active {
		background: var(--nv-surface-2);
	}

	.cvm-sheet-label {
		flex: 1;
		min-width: 0;
		font-size: 15px;
		font-weight: 500;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.cvm-sheet-mono {
		flex: 1;
		min-width: 0;
		font-family: var(--nv-font-mono);
		font-size: 13.5px;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.cvm-hidden {
		margin: 0;
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 6px 8px 10px;
		border-bottom: 1px solid var(--nv-border);
		font-family: var(--nv-font-mono);
		font-size: 11.5px;
		color: var(--nv-text-3);
	}

	.cvm-hidden-foot {
		border-bottom: 0;
		border-top: 1px solid var(--nv-border);
		padding: 10px 8px 4px;
	}

	.cvm-sheet-cta {
		display: flex;
		flex-direction: column;
		padding-top: 8px;
	}
</style>
