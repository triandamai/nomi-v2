<script lang="ts">
	import { AppWindow, Check, Copy, ExternalLink, Globe, History, Network, Server, Zap } from '@lucide/svelte';
	import type { HostingMap } from '$lib/adapters/api';
	import { m } from '$lib/paraglide/messages';
	import { regionPlace } from '$lib/projects/regions';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';

	export type HostingPanelProps = {
		map: HostingMap | null;
		loading?: boolean;
		failed?: boolean;
		onPublish?: () => void;
		onRetry?: () => void;
	};

	let { map, loading = false, failed = false, onPublish, onRetry }: HostingPanelProps = $props();

	const FUNCTIONS_SHOWN = 6;
	const HOSTS: Record<string, string> = { cloud_run: 'Cloud run', fly: 'Managed compute', cloudflare: 'Worker platform' };

	type Glyph = typeof Globe;
	type Tone = 'good' | 'wait' | 'bad' | 'quiet';
	type State = { text: string; tone: Tone };

	function relayState(state: string): State {
		if (state === 'ready') return { text: m.hosting_state_ready(), tone: 'good' };
		if (state === 'failed') return { text: m.hosting_state_failed(), tone: 'bad' };
		if (state === 'sleeping') return { text: m.hosting_state_asleep(), tone: 'quiet' };
		return { text: m.hosting_state_creating(), tone: 'wait' };
	}

	function regionName(code: string | null): string {
		if (!code) return m.hosting_region_unknown();
		const place = regionPlace(code);
		return place ? `${place} (${code})` : code;
	}

	const plain = (url: string) => url.replace(/^https?:\/\//, '').replace(/\/$/, '');

	let copied = $state<string | null>(null);
	let copyTimer: ReturnType<typeof setTimeout> | undefined;

	async function copy(name: string, url: string) {
		try {
			await navigator.clipboard.writeText(url);
		} catch {
			return;
		}
		copied = name;
		clearTimeout(copyTimer);
		copyTimer = setTimeout(() => (copied = null), 1600);
	}

	$effect(() => () => clearTimeout(copyTimer));
</script>

{#snippet place(text: string, url: string | null)}
	{#if url}
		<a class="hp-link" href={url} target="_blank" rel="noreferrer" title={text} aria-label={text}>
			<span class="hp-long">{text}</span>
			<span class="hp-glyph" aria-hidden="true"><Icon icon={ExternalLink} size={16} /></span>
		</a>
	{:else}
		<span class="hp-long" title={text}>{text}</span>
	{/if}
{/snippet}

{#snippet status(state: State)}
	<span class="hp-status" data-tone={state.tone}>{state.text}</span>
{/snippet}

{#snippet head(icon: Glyph, title: string)}
	<div class="hp-head">
		<span class="hp-glyph" aria-hidden="true"><Icon {icon} size={16} /></span>
		<span class="hp-title">{title}</span>
	</div>
{/snippet}

{#snippet row(icon: Glyph, label: string, value: string)}
	<div class="hp-row">
		<span class="hp-glyph" aria-hidden="true"><Icon {icon} size={16} /></span>
		<span class="hp-label">{label}</span>
		<span class="hp-value">{value}</span>
	</div>
{/snippet}

{#snippet address(name: string, url: string)}
	<div class="hp-row">
		<span class="hp-glyph" aria-hidden="true"><Icon icon={Globe} size={16} /></span>
		<span class="hp-label">{m.hosting_address()}</span>
		<div class="hp-line">
			{@render place(plain(url), url)}
			<button type="button" class="hp-copy" aria-label={copied === name ? m.copy_done() : m.hosting_copy({ name })} onclick={() => void copy(name, url)}>
				<Icon icon={copied === name ? Check : Copy} size={16} />
			</button>
		</div>
	</div>
{/snippet}

{#snippet domain(label: string, hostname: string, url: string | null, state: State)}
	<div class="hp-row">
		<span class="hp-glyph" aria-hidden="true"><Icon icon={Globe} size={16} /></span>
		<span class="hp-label">{label}</span>
		{@render status(state)}
		<div class="hp-line">{@render place(hostname, url)}</div>
	</div>
{/snippet}

<section class="hp-root" aria-label={m.hosting_map()}>
	{#if failed && !map}
		<StateBanner kind="error" title={m.hosting_failed_title()} detail={m.hosting_failed_body()} actionLabel={onRetry ? m.action_retry() : undefined} onAction={onRetry} />
	{:else if !map}
		<div class="hp-canvas" aria-busy={loading}>
			<div class="hp-map">
				{#each [0, 1, 2] as one (one)}
					<div class="hp-wait"><Skeleton shape="card" height="200px" /></div>
				{/each}
			</div>
		</div>
	{:else if !map.app}
		<StateBanner kind="empty" title={m.hosting_none_title()} detail={m.hosting_none_body()} actionLabel={onPublish ? m.hosting_publish() : undefined} onAction={onPublish} />
	{:else}
		{@const app = map.app}
		<div class="hp-canvas">
			<ol class="hp-map">
				<li class="hp-zone" aria-label={app.name}>
					<span class="hp-region">{regionName(app.region)}</span>
					<div class="hp-card">
						{@render head(AppWindow, app.name)}
						<div class="hp-rows">
							{@render row(Server, m.hosting_host(), HOSTS[app.host] ?? m.hosting_host_nomi())}
							{@render row(History, m.hosting_version(), `#${app.version}`)}
						</div>
					</div>
					{#if app.url || app.domains.length}
						<div class="hp-card" data-below>
							{@render head(Globe, m.hosting_domains())}
							<div class="hp-rows">
								{#if app.url}
									{@render domain(m.hosting_own_address(), plain(app.url), app.url, { text: m.hosting_state_ready(), tone: 'good' })}
								{/if}
								{#each app.domains as own (own.hostname)}
									{@render domain(
										m.hosting_own_domain(),
										own.hostname,
										own.ready ? `https://${own.hostname}` : null,
										own.ready ? { text: m.hosting_domain_ready(), tone: 'good' } : { text: m.hosting_domain_waiting(), tone: 'wait' },
									)}
								{/each}
							</div>
						</div>
					{/if}
				</li>
				{#if map.relay}
					<li class="hp-zone" aria-label={m.hosting_relay()}>
						<span class="hp-region">{regionName(map.relay.region)}</span>
						<div class="hp-card">
							{@render head(Network, m.hosting_relay())}
							<div class="hp-rows">
								<div class="hp-row">
									<span class="hp-glyph" aria-hidden="true"><Icon icon={Server} size={16} /></span>
									<span class="hp-label">{m.hosting_status()}</span>
									{@render status(relayState(map.relay.state))}
								</div>
								{#if map.relay.url}{@render address(m.hosting_relay(), map.relay.url)}{/if}
							</div>
						</div>
					</li>
				{/if}
				{#if map.functions}
					{@const names = map.functions.names}
					{#if map.functions.url || names}
						<li class="hp-zone" aria-label={m.hosting_functions()}>
							<span class="hp-region">{regionName(map.functions.region)}</span>
							<div class="hp-card">
								{@render head(Zap, m.hosting_functions())}
								<div class="hp-rows">
									{#if map.functions.url}{@render address(m.hosting_functions(), map.functions.url)}{/if}
									{#each names?.slice(0, FUNCTIONS_SHOWN) ?? [] as name (name)}
										<div class="hp-row">
											<span class="hp-glyph" aria-hidden="true"><Icon icon={Zap} size={16} /></span>
											<span class="hp-name">{name}</span>
										</div>
									{/each}
									{#if names && !names.length}<span class="hp-label">{m.hosting_functions_none()}</span>{/if}
									{#if names && names.length > FUNCTIONS_SHOWN}
										<span class="hp-label">{m.hosting_functions_more({ count: names.length - FUNCTIONS_SHOWN })}</span>
									{/if}
								</div>
							</div>
						</li>
					{/if}
				{/if}
			</ol>
		</div>
	{/if}
</section>

<style>
	.hp-root {
		container-type: inline-size;
		width: 100%;
		min-width: 0;
		color: var(--nv-text);
	}

	.hp-canvas {
		box-sizing: border-box;
		min-width: 0;
		padding: 24px;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-lg);
		background-color: var(--nv-rail);
		background-image: radial-gradient(var(--nv-canvas-dot) 1px, transparent 1px);
		background-size: 16px 16px;
	}

	.hp-map {
		--hp-gap: 24px;
		--hp-pad: 12px;
		display: flex;
		min-width: 0;
		align-items: flex-start;
		gap: var(--hp-gap);
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.hp-wait,
	.hp-zone {
		min-width: 0;
		max-width: 360px;
		flex: 1 1 0;
	}

	.hp-zone {
		position: relative;
		display: flex;
		box-sizing: border-box;
		flex-direction: column;
		gap: 12px;
		padding: var(--hp-pad);
		border-radius: var(--nv-r-xl);
		background: color-mix(in oklab, var(--nv-text) 5%, var(--nv-rail));
	}

	.hp-region {
		padding-inline: 4px;
		font-size: var(--nv-text-meta);
		line-height: 1.4;
		color: var(--nv-text-2);
		overflow-wrap: anywhere;
	}

	.hp-card {
		position: relative;
		min-width: 0;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
	}

	.hp-zone + .hp-zone .hp-card::before {
		position: absolute;
		top: 23px;
		right: calc(100% + 1px);
		width: calc(var(--hp-gap) + 2 * var(--hp-pad));
		height: 1px;
		background: var(--nv-input-border);
		content: '';
	}

	.hp-card[data-below]::before {
		position: absolute;
		bottom: calc(100% + 1px);
		left: 24px;
		width: 1px;
		height: 12px;
		background: var(--nv-input-border);
		content: '';
	}

	.hp-head {
		display: flex;
		box-sizing: border-box;
		min-height: 48px;
		align-items: center;
		gap: 12px;
		padding: 12px 16px;
		border-bottom: 1px solid var(--nv-border);
	}

	.hp-glyph {
		display: inline-flex;
		width: 16px;
		flex-shrink: 0;
		color: var(--nv-text-2);
	}

	.hp-title {
		min-width: 0;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium);
		line-height: 1.4;
		overflow-wrap: anywhere;
	}

	.hp-rows {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 12px;
		padding: 16px;
	}

	.hp-row {
		display: grid;
		min-width: 0;
		align-items: center;
		gap: 4px 12px;
		grid-template-columns: 16px minmax(0, 1fr) auto;
	}

	.hp-label,
	.hp-value,
	.hp-name,
	.hp-status,
	.hp-long {
		min-width: 0;
		font-size: var(--nv-text-body);
		line-height: 1.4;
	}

	.hp-label,
	.hp-long {
		color: var(--nv-text-2);
	}

	.hp-value {
		text-align: end;
		font-variant-numeric: tabular-nums;
	}

	.hp-name {
		grid-column: 2 / -1;
		overflow-wrap: anywhere;
	}

	.hp-line {
		display: flex;
		min-width: 0;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		grid-column: 2 / -1;
	}

	.hp-long {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.hp-link {
		position: relative;
		display: inline-flex;
		min-width: 0;
		align-items: center;
		gap: 8px;
		border-radius: var(--nv-r-xs);
		text-decoration: none;
	}

	.hp-status {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		color: var(--nv-accent-text);
	}

	.hp-status::before {
		width: 8px;
		height: 8px;
		flex-shrink: 0;
		border-radius: var(--nv-r-pill);
		background: currentColor;
		content: '';
	}

	.hp-status[data-tone='wait'] {
		color: var(--nv-warn);
	}

	.hp-status[data-tone='bad'] {
		color: var(--nv-danger);
	}

	.hp-status[data-tone='quiet'] {
		color: var(--nv-text-2);
	}

	.hp-copy {
		display: inline-flex;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		margin-block: -8px;
		margin-inline-end: -8px;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	.hp-link:focus-visible,
	.hp-copy:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: 1px;
	}

	@media (hover: hover) and (pointer: fine) {
		.hp-copy:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}

		.hp-link:hover :is(.hp-long, .hp-glyph) {
			color: var(--nv-text);
		}

		.hp-link:hover .hp-long {
			text-decoration: underline;
			text-underline-offset: 4px;
		}
	}

	@container (max-width: 800px) {
		.hp-map {
			flex-direction: column;
			align-items: center;
		}

		.hp-wait,
		.hp-zone {
			width: 100%;
			max-width: 440px;
			flex: none;
		}

		.hp-zone + .hp-zone .hp-card::before {
			content: none;
		}

		.hp-zone + .hp-zone::before {
			position: absolute;
			bottom: 100%;
			left: 50%;
			width: 1px;
			height: var(--hp-gap);
			background: var(--nv-input-border);
			content: '';
		}
	}

	@container (max-width: 440px) {
		.hp-canvas {
			padding: 12px;
		}

		.hp-copy {
			width: 44px;
			height: 44px;
			margin-block: -12px;
			margin-inline-end: calc((16px - 44px) / 2);
		}

		.hp-link::before {
			position: absolute;
			inset: -12px 0;
			content: '';
		}
	}
</style>
