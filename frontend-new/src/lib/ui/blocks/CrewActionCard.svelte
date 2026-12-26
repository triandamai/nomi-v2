<script lang="ts">
	import { ArrowUpRight, Bell, Check, Clock, Globe, Plug, ShieldOff } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Badge from '../primitives/Badge.svelte';
	import Button from '../primitives/Button.svelte';

	export type BoundaryAlternative = {
		agent: CrewId;
		title: string;
		detail?: string;
		href?: string;
		message?: string;
	};

	type Props = {
		kind: 'reminder' | 'connect' | 'boundary' | 'link';
		agent?: CrewId;
		title?: string;
		notes?: string;
		dueAt?: string;
		recurrence?: string | null;
		done?: boolean;
		service?: string;
		reason?: string;
		scopes?: string[];
		alternatives?: BoundaryAlternative[];
		href?: string;
		host?: string;
		description?: string;
		image?: string;
		doneLabel?: string;
		snoozeLabel?: string;
		connectLabel?: string;
		onDone?: () => void;
		onSnooze?: () => void;
		onConnect?: () => void;
		onAlternative?: (alt: BoundaryAlternative) => void;
		class?: string;
	};

	let {
		kind,
		agent = 'nomi',
		title = '',
		notes,
		dueAt,
		recurrence = null,
		done = false,
		service = '',
		reason = '',
		scopes = [],
		alternatives = [],
		href = '',
		host = '',
		description,
		image,
		doneLabel = 'Done',
		snoozeLabel = 'Remind later',
		connectLabel = 'Connect',
		onDone,
		onSnooze,
		onConnect,
		onAlternative,
		class: className = '',
	}: Props = $props();

	function isExternal(url: string): boolean {
		return url.startsWith('http://') || url.startsWith('https://');
	}
</script>

{#if kind === 'link'}
	<a
		{href}
		target={isExternal(href) ? '_blank' : undefined}
		rel={isExternal(href) ? 'noopener noreferrer' : undefined}
		class={`ca-link ${className}`.trim()}
	>
		{#if image}
			<img src={image} alt="" class="ca-thumb" />
		{/if}
		<div class="ca-link-copy">
			<span class="ca-host">
				<Icon icon={Globe} size={12} />
				<span>{host}</span>
			</span>
			<span class="ca-link-title">{title}</span>
			{#if description}
				<span class="ca-desc">{description}</span>
			{/if}
		</div>
		<span class="ca-ext" aria-hidden="true">
			<Icon icon={ArrowUpRight} size={15} />
		</span>
	</a>
{:else}
	<section class={`ca-card ${className}`.trim()} data-kind={kind} aria-label={title || service || kind}>
		{#if kind === 'reminder'}
			<div class="ca-split">
				<div class="ca-rem-body">
					<span class="ca-icon" data-done={done ? 'true' : undefined} aria-hidden="true">
						<Icon icon={done ? Check : Bell} size={16} />
					</span>
					<div class="ca-copy">
						<h3 class="ca-title" data-done={done ? 'true' : undefined}>{title}</h3>
						<div class="ca-meta-row">
							{#if dueAt}
								<span class="ca-meta">
									<Icon icon={Clock} size={13} />
									<span>{dueAt}</span>
								</span>
							{/if}
							{#if recurrence}
								<Badge tone="neutral">{recurrence}</Badge>
							{/if}
						</div>
						{#if notes}
							<p class="ca-desc">{notes}</p>
						{/if}
					</div>
					{#if done}
						<Badge tone="accent">Done</Badge>
					{/if}
				</div>
				{#if !done}
					<footer class="ca-foot">
						<div class="ca-actions">
							{#if onSnooze}
								<Button variant="secondary" size="sm" onclick={() => onSnooze?.()}>
									{snoozeLabel}
								</Button>
							{/if}
							<Button variant="primary" size="sm" onclick={() => onDone?.()}>
								<Icon icon={Check} size={14} />
								<span>{doneLabel}</span>
							</Button>
						</div>
					</footer>
				{/if}
			</div>
		{:else if kind === 'connect'}
			<div class="ca-split">
				<div class="ca-connect-body">
					<span class="ca-mascot" aria-hidden="true">
						<Mascot {agent} size={32} live mood="idle" />
					</span>
					<div class="ca-copy">
						<h3 class="ca-title">{title || `Connect ${service}`}</h3>
						{#if reason}
							<p class="ca-desc">{reason}</p>
						{/if}
						{#if scopes.length > 0}
							<div class="ca-scopes">
								{#each scopes as scope (scope)}
									<Badge tone="neutral">{scope}</Badge>
								{/each}
							</div>
						{/if}
					</div>
				</div>
				<footer class="ca-foot">
					<div class="ca-actions">
						<Button variant="primary" size="sm" onclick={() => onConnect?.()}>
							<Icon icon={Plug} size={14} />
							<span>{connectLabel} {service}</span>
						</Button>
					</div>
				</footer>
			</div>
		{:else}
			<div class="ca-boundary">
				<div class="ca-connect-top">
					<span class="ca-icon" aria-hidden="true">
						<Icon icon={ShieldOff} size={16} />
					</span>
					<div class="ca-copy">
						<h3 class="ca-title">{title}</h3>
						{#if reason}
							<p class="ca-desc">{reason}</p>
						{/if}
					</div>
				</div>
				{#if alternatives.length > 0}
					<div class="ca-alts">
						{#each alternatives as alt, idx (idx)}
							{#if alt.href}
								<a
									href={alt.href}
									target={isExternal(alt.href) ? '_blank' : undefined}
									rel={isExternal(alt.href) ? 'noopener noreferrer' : undefined}
									class="ca-alt-row"
								>
									<span class="ca-mascot" aria-hidden="true"><Mascot agent={alt.agent} size={20} live mood="idle" /></span>
									<span class="ca-copy">
										<span class="ca-alt-title">{alt.title}</span>
										{#if alt.detail}<span class="ca-desc">{alt.detail}</span>{/if}
									</span>
									<span class="ca-ext" aria-hidden="true"><Icon icon={ArrowUpRight} size={14} /></span>
								</a>
							{:else}
								<button type="button" class="ca-alt-row" onclick={() => onAlternative?.(alt)}>
									<span class="ca-mascot" aria-hidden="true"><Mascot agent={alt.agent} size={20} live mood="idle" /></span>
									<span class="ca-copy">
										<span class="ca-alt-title">{alt.title}</span>
										{#if alt.detail}<span class="ca-desc">{alt.detail}</span>{/if}
									</span>
									<span class="ca-ext" aria-hidden="true"><Icon icon={ArrowUpRight} size={14} /></span>
								</button>
							{/if}
						{/each}
					</div>
				{/if}
			</div>
		{/if}
	</section>
{/if}

<style>
	.ca-card,
	.ca-link {
		container-type: inline-size;
		display: flex;
		width: 100%;
		min-width: 0;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.ca-card {
		flex-direction: column;
	}

	.ca-link {
		align-items: center;
		gap: 12px;
		padding: 13px 16px;
		color: inherit;
		text-decoration: none;
		touch-action: manipulation;
		-webkit-tap-highlight-color: transparent;
		transition: border-color var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ca-link:active {
		transform: scale(0.99);
	}

	@media (hover: hover) and (pointer: fine) {
		.ca-link:hover {
			border-color: var(--nv-border-strong);
			background: var(--nv-surface-hover);
		}
	}

	.ca-thumb {
		width: 56px;
		height: 56px;
		flex-shrink: 0;
		border-radius: var(--nv-r-sm);
		object-fit: cover;
		outline: 1px solid var(--nv-img-outline);
		outline-offset: -1px;
	}

	.ca-link-copy,
	.ca-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 3px;
	}

	.ca-mascot {
		display: inline-flex;
		flex-shrink: 0;
		margin-top: 1px;
	}

	.ca-host {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.ca-link-title,
	.ca-title {
		margin: 0;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.3;
		letter-spacing: -0.01em;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.ca-title[data-done='true'] {
		color: var(--nv-text-3);
		text-decoration: line-through;
	}

	.ca-desc {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.45;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.ca-ext {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-text-3);
	}

	.ca-split {
		display: flex;
		width: 100%;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
	}

	.ca-rem-body {
		display: flex;
		min-width: 0;
		flex: 1;
		align-items: center;
		gap: 12px;
		padding: 14px 16px;
	}

	.ca-connect-body {
		display: flex;
		min-width: 0;
		flex: 1;
		align-items: flex-start;
		gap: 12px;
		padding: 14px 16px;
	}

	.ca-icon {
		display: inline-flex;
		width: 36px;
		height: 36px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-2);
	}

	.ca-icon[data-done='true'] {
		border-color: color-mix(in oklab, var(--nv-accent) 35%, transparent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.ca-meta-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
	}

	.ca-meta {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.ca-foot {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: flex-end;
		gap: 10px;
		padding: 14px 16px 14px 0;
	}

	.ca-scopes {
		display: flex;
		min-width: 0;
		flex-wrap: wrap;
		gap: 6px;
		padding-top: 6px;
	}

	.ca-actions {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
		margin-inline-start: auto;
	}

	.ca-boundary {
		display: flex;
		flex-direction: column;
		gap: 14px;
		padding: 14px 16px;
	}

	.ca-connect-top {
		display: flex;
		align-items: flex-start;
		gap: 12px;
	}

	.ca-alts {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.ca-alt-row {
		display: flex;
		width: 100%;
		min-height: 44px;
		align-items: center;
		gap: 10px;
		padding: 10px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text);
		text-align: start;
		text-decoration: none;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition: border-color var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ca-alt-row:active {
		transform: scale(0.985);
	}

	@media (hover: hover) and (pointer: fine) {
		.ca-alt-row:hover {
			border-color: var(--nv-border-strong);
			background: var(--nv-surface-hover);
		}
	}

	.ca-alt-title {
		font-size: var(--nv-text-body);
		font-weight: 500;
		color: var(--nv-text);
	}

	@container (max-width: 440px) {
		.ca-split {
			flex-direction: column;
			align-items: stretch;
			gap: 0;
		}

		.ca-rem-body,
		.ca-connect-body,
		.ca-boundary {
			padding: 14px;
		}

		.ca-foot {
			flex-direction: column;
			align-items: stretch;
			gap: 10px;
			padding: 12px 14px;
			border-top: 1px solid var(--nv-border);
			background: var(--nv-rail);
		}

		.ca-actions {
			display: grid;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
			width: 100%;
			margin-inline-start: 0;
		}

		.ca-actions :global(.nv-btn) {
			min-height: 44px;
			font-size: var(--nv-text-control);
			border-radius: var(--nv-r-md);
		}
	}
</style>
