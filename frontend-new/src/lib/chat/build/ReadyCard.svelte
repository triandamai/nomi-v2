<script lang="ts">
	import { ChevronRight } from '@lucide/svelte';
	import type { BuildReady } from '$lib/adapters/build';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { m } from '$lib/paraglide/messages';
	import Button from '$lib/ui/primitives/Button.svelte';

	type Props = Omit<BuildReady, 'version'> & {
		newest: boolean;
		onopen: (path: string) => void;
		onShare?: () => void;
		onPublish?: () => void;
		onLooks?: () => void;
		onRetry?: () => void;
		onHelp?: () => void;
	};
	let { pages, leftOut, problems, first, newest, onopen, onShare, onPublish, onLooks, onRetry, onHelp }: Props = $props();

	const works = $derived(problems.length === 0);
	const small = $derived(!first && works && leftOut.length === 0);
	type Action = { label: string; variant: 'primary' | 'secondary' | 'ghost'; run?: () => void; href?: string };
	const choices = $derived<Action[]>(
		!newest
			? []
			: works
				? [
						{ label: m.ready_share(), run: onShare, variant: 'primary' },
						{ label: m.ready_publish(), run: onPublish, variant: 'secondary' },
						{ label: m.ready_looks(), run: first ? onLooks : undefined, variant: 'ghost' },
					]
				: [
						{ label: m.ready_retry(), run: onRetry, variant: 'primary' },
						{ label: m.note_help(), run: onHelp, variant: 'ghost', href: '/settings/help' },
					],
	);
	const actions = $derived(choices.filter((one) => one.run));
</script>

{#snippet lines(title: string, list: string[])}
	{#if list.length > 0}
		<div class="rc-part">
			<h4 class="rc-head">{title}</h4>
			<ul class="rc-lines">
				{#each list as line, index (index)}<li>{line}</li>{/each}
			</ul>
		</div>
	{/if}
{/snippet}

{#if small}
	<p class="rc-small">
		<span>{m.ready_title()}</span>
		{#each pages as page (page.path)}
			<button type="button" class="rc-link" aria-label={m.build_page_open({ name: page.name })} onclick={() => onopen(page.path)}>{page.name}</button>
		{/each}
	</p>
{:else}
	<section class="rc-card" data-card data-broken={works ? undefined : 'true'}>
		<h3 class="rc-title">{works ? m.ready_title() : m.ready_except()}</h3>
		{@render lines(m.ready_problems(), problems)}
		{#if pages.length > 0}
			<div class="rc-part">
				{#if !works}<h4 class="rc-head">{m.ready_works()}</h4>{/if}
				<ul class="rc-pages">
					{#each pages as page (page.path)}
						<li>
							<button type="button" class="rc-page" aria-label={m.build_page_open({ name: page.name })} onclick={() => onopen(page.path)}>
								<span class="rc-name">{page.name}</span>
								<span class="rc-chev" aria-hidden="true"><Icon icon={ChevronRight} size={13} /></span>
							</button>
						</li>
					{/each}
				</ul>
			</div>
		{/if}
		{@render lines(m.ready_left_out(), leftOut)}
		{#if actions.length > 0}
			<div class="rc-actions" data-actions>
				{#each actions as action (action.label)}
					<Button variant={action.variant} href={action.href} onclick={() => action.run?.()}>{action.label}</Button>
				{/each}
			</div>
		{/if}
	</section>
{/if}

<style>
	.rc-card {
		container-type: inline-size;
		display: flex;
		width: 100%;
		min-width: 0;
		flex-direction: column;
		gap: 14px;
		padding: 16px 18px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
	}

	.rc-title {
		margin: 0;
		font-size: 14px;
		font-weight: 500;
		line-height: 1.4;
		color: var(--nv-text);
	}

	.rc-part {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 4px;
	}

	.rc-head {
		margin: 0;
		font-size: 12px;
		font-weight: 500;
		line-height: 1.5;
		color: var(--nv-text-3);
	}

	.rc-lines,
	.rc-pages {
		display: flex;
		flex-direction: column;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.rc-lines {
		gap: 4px;
		font-size: 14px;
		line-height: 1.5;
		color: var(--nv-text-2);
		overflow-wrap: anywhere;
		text-wrap: pretty;
	}

	.rc-card[data-broken] .rc-part:first-of-type .rc-lines {
		color: var(--nv-text);
	}

	.rc-pages {
		border-block: 1px solid var(--nv-border);
	}

	.rc-pages li + li {
		border-top: 1px solid var(--nv-border);
	}

	.rc-page {
		display: flex;
		width: 100%;
		min-height: 40px;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 8px 0;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font: inherit;
		font-size: 14px;
		text-align: start;
		cursor: pointer;
		touch-action: manipulation;
	}

	.rc-name {
		min-width: 0;
		overflow-wrap: anywhere;
	}

	.rc-chev {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-text-3);
		transition: transform var(--nv-dur-base) var(--nv-ease-out);
	}

	.rc-actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
	}

	.rc-small {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: 2px 12px;
		margin: 0;
		font-size: 14px;
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.rc-link {
		min-height: 28px;
		padding: 0;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font: inherit;
		font-weight: 500;
		text-decoration: underline;
		text-decoration-color: var(--nv-border-strong);
		text-underline-offset: 3px;
		cursor: pointer;
		touch-action: manipulation;
	}

	@media (hover: hover) and (pointer: fine) {
		.rc-page:hover .rc-name,
		.rc-link:hover {
			text-decoration: underline;
			text-decoration-color: currentColor;
			text-underline-offset: 3px;
		}
	}

	@media (max-width: 640px), (pointer: coarse) {
		.rc-page,
		.rc-link,
		.rc-actions :global(button) {
			min-height: 44px;
		}
	}

	@container (max-width: 380px) {
		.rc-actions {
			flex-direction: column;
			align-items: stretch;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.rc-chev {
			transition: none;
		}
	}
</style>
