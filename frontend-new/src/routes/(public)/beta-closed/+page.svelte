<script lang="ts">
	import { onMount } from 'svelte';
	import { invalidateAll } from '$app/navigation';
	import { ArrowRight, Download, FolderGit2, LogOut, RefreshCw } from '@lucide/svelte';
	import { enhance } from '$app/forms';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { fileSize } from '$lib/design/studioExport';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import LaunchBadge from '../_components/LaunchBadge.svelte';
	import type { PageProps } from './$types';

	let { data, form }: PageProps = $props();

	let requesting = $state(false);
	let checking = $state(false);

	const count = (value: number) => value.toLocaleString(getLocale() === 'en' ? 'en-GB' : 'id-ID');
	const story = $derived(data.story ? m.beta_closed_story({ builders: count(data.story.builders), apps: count(data.story.apps_built), chats: count(data.story.chats) }) : m.beta_closed_story_short());
	const exportState = $derived(form?.requested ? 'preparing' : data.dataExport.kind);

	async function checkExportStatus() {
		if (checking) return;
		checking = true;
		try {
			await invalidateAll();
		} finally {
			checking = false;
		}
	}

	onMount(() => {
		const timer = setInterval(() => {
			if (exportState === 'preparing' && document.visibilityState === 'visible') {
				void checkExportStatus();
			}
		}, 4000);
		return () => clearInterval(timer);
	});
</script>

<svelte:head>
	<title>{m.beta_closed_title()}</title>
</svelte:head>

<article class="bc" aria-labelledby="bc-title">
	<header class="bc-head">
		<span class="bc-kicker">{m.beta_closed_kicker()}</span>
		<h1 id="bc-title" class="bc-h1">{m.beta_closed_heading()}</h1>
	</header>

	<p class="bc-p bc-first">{story}</p>

	<section class="bc-block" aria-labelledby="bc-learned">
		<h2 id="bc-learned" class="bc-h2">{m.beta_closed_learned_title()}</h2>
		<p class="bc-p">{m.beta_closed_learned()}</p>
	</section>

	<section class="bc-block" aria-labelledby="bc-why">
		<h2 id="bc-why" class="bc-h2">{m.beta_closed_why_title()}</h2>
		<p class="bc-p">{m.beta_closed_why()}</p>
	</section>

	<section class="bc-front" aria-labelledby="bc-front">
		<LaunchBadge date={data.launchDate} now={data.now} />
		<h2 id="bc-front" class="bc-front-title">{m.beta_closed_front_title()}</h2>
		<p class="bc-front-text">{m.beta_closed_front()}</p>
	</section>

	<section class="bc-block" aria-labelledby="bc-keep">
		<h2 id="bc-keep" class="bc-h2">{m.beta_closed_keep_title()}</h2>
		<p class="bc-p">{m.beta_closed_keep()}</p>

		<div class="bc-downloads">
			<h3 class="bc-h3">{m.beta_closed_projects()}</h3>
			{#if data.projects === null}
				<StateBanner kind="error" title={m.beta_closed_projects_error()} />
			{:else if data.projects.length === 0}
				<p class="bc-muted">{m.beta_closed_projects_empty()}</p>
			{:else}
				<ul class="bc-list">
					{#each data.projects as project (project.id)}
						<li class="bc-row">
							<span class="bc-row-icon" aria-hidden="true"><Icon icon={FolderGit2} size={16} /></span>
							<span class="bc-row-info">
								<span class="bc-row-name">{project.name}</span>
								{#if project.workspace}
									<span class="bc-row-ws">{project.workspace}</span>
								{/if}
							</span>
							<a class="bc-row-action" href={`/projects/${encodeURIComponent(project.id)}/export`} download aria-label={m.beta_closed_project_download_label({ name: project.name })}>
								<Icon icon={Download} size={14} />
								<span>{m.beta_closed_project_download()}</span>
							</a>
						</li>
					{/each}
				</ul>
			{/if}

			<h3 class="bc-h3">{m.beta_closed_data()}</h3>
			<div class="bc-data">
				<p class="bc-muted">{m.beta_closed_data_text()}</p>
				{#if exportState === 'ready' && data.dataExport.kind === 'ready'}
					<a class="bc-primary-link" href="/settings/legal/export" download>
						<Icon icon={Download} size={14} />
						<span>{m.beta_closed_data_ready({ size: fileSize(data.dataExport.sizeBytes) })}</span>
					</a>
				{:else if exportState === 'preparing'}
					<div class="bc-preparing" role="status">
						<p class="bc-status">{m.beta_closed_data_preparing()}</p>
						<Button variant="secondary" size="sm" type="button" disabled={checking} onclick={checkExportStatus}>
							<Icon icon={RefreshCw} size={13} />
							<span>{m.beta_closed_data_check()}</span>
						</Button>
					</div>
				{:else}
					{#if exportState === 'failed' || form?.requested === false}
						<p class="bc-status" data-tone="error" role="alert">{m.beta_closed_data_failed()}</p>
					{/if}
					<form
						method="POST"
						action="?/requestExport"
						use:enhance={() => {
							requesting = true;
							return async ({ update }) => {
								await update();
								requesting = false;
							};
						}}
					>
						<Button variant="secondary" type="submit" disabled={requesting}>
							<span>{m.beta_closed_data_request()}</span>
						</Button>
					</form>
				{/if}
			</div>
		</div>
	</section>

	<footer class="bc-sign">
		<Mascot agent="nomi" size={32} live={false} />
		<span class="bc-sign-name">{m.beta_closed_sign()}</span>
	</footer>

	<div class="bc-actions">
		<a class="bc-link" href="/manifesto">
			<span>{m.beta_closed_manifesto()}</span>
			<Icon icon={ArrowRight} size={14} />
		</a>
		<form method="POST" action="/sign-out">
			<input type="hidden" name="redirect_to" value={data.waitlistHome} />
			<Button variant="ghost" type="submit">
				<Icon icon={LogOut} size={14} />
				<span>{m.beta_closed_sign_out()}</span>
			</Button>
		</form>
	</div>
</article>

<style>
	.bc {
		display: flex;
		width: var(--ps-column);
		flex-direction: column;
		gap: 40px;
		margin: 0 auto 72px;
		padding-block: 64px 24px;
	}

	.bc-head {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.bc-kicker {
		color: var(--nv-accent-text);
		font-size: 14px;
		font-weight: 600;
	}

	.bc-h1 {
		margin: 0;
		font-size: clamp(34px, 5.4vw, 52px);
		font-weight: 650;
		line-height: 1.06;
		letter-spacing: -0.035em;
		text-wrap: balance;
		overflow-wrap: anywhere;
	}

	.bc-block {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	.bc-h2 {
		margin: 0;
		color: var(--nv-text-3);
		font-size: 16px;
		font-weight: 600;
		letter-spacing: -0.005em;
	}

	.bc-h3 {
		margin: 8px 0 0;
		font-size: 15px;
		font-weight: 600;
	}

	.bc-p {
		margin: 0;
		font-size: clamp(18px, 2vw, 20px);
		line-height: 1.6;
		text-wrap: pretty;
	}

	.bc-first {
		font-size: clamp(21px, 2.6vw, 25px);
		font-weight: 550;
		line-height: 1.45;
		letter-spacing: -0.012em;
	}

	.bc-front {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 10px;
		padding: 24px;
		border-radius: var(--nv-r-xl);
		border: 1px solid color-mix(in oklab, var(--nv-accent) 30%, transparent);
		background: var(--nv-accent-soft);
	}

	.bc-front-title {
		margin: 0;
		font-size: clamp(22px, 2.8vw, 28px);
		font-weight: 650;
		letter-spacing: -0.02em;
		text-wrap: balance;
	}

	.bc-front-text {
		margin: 0;
		color: var(--nv-text-2);
		font-size: 16px;
		line-height: 1.55;
	}

	.bc-downloads {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 20px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.bc-list {
		display: flex;
		flex-direction: column;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.bc-row {
		display: flex;
		align-items: center;
		gap: 12px;
		min-height: 52px;
		padding-block: 6px;
		border-bottom: 1px solid var(--nv-border);
	}

	.bc-row:last-child {
		border-bottom: 0;
	}

	.bc-row-icon {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-text-3);
	}

	.bc-row-info {
		display: flex;
		flex: 1;
		min-width: 0;
		flex-direction: column;
		gap: 2px;
	}

	.bc-row-name {
		font-size: 15px;
		font-weight: 500;
		line-height: 1.4;
		overflow-wrap: anywhere;
	}

	.bc-row-ws {
		color: var(--nv-text-3);
		font-size: 12.5px;
		line-height: 1.3;
	}

	.bc-preparing {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 10px 14px;
	}

	.bc-row-action,
	.bc-primary-link {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		min-height: 40px;
		padding-inline: 12px;
		border-radius: var(--nv-r-md);
		font-size: 13.5px;
		font-weight: 600;
		text-decoration: none;
		white-space: nowrap;
		transition: background-color var(--nv-dur-fast) ease;
	}

	.bc-row-action {
		flex-shrink: 0;
		border: 1px solid var(--nv-border-strong);
		color: var(--nv-text);
	}

	.bc-row-action:hover {
		background: var(--nv-surface-hover);
	}

	.bc-primary-link {
		align-self: flex-start;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	.bc-data {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 10px;
	}

	.bc-muted {
		margin: 0;
		color: var(--nv-text-2);
		font-size: 14.5px;
		line-height: 1.5;
	}

	.bc-status {
		margin: 0;
		font-size: 14px;
		line-height: 1.5;
	}

	.bc-status[data-tone='error'] {
		color: var(--nv-danger);
	}

	.bc-sign {
		display: flex;
		align-items: center;
		gap: 12px;
	}

	.bc-sign-name {
		font-size: 16px;
		font-weight: 600;
	}

	.bc-actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding-top: 20px;
		border-top: 1px solid var(--nv-border);
	}

	.bc-link {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		min-height: 44px;
		color: var(--nv-accent-text);
		font-weight: 600;
		text-decoration: none;
	}

	.bc-link:hover {
		text-decoration: underline;
		text-underline-offset: 3px;
	}

	@media (max-width: 640px) {
		.bc {
			gap: 32px;
			padding-block: 36px 16px;
		}

		.bc-front,
		.bc-downloads {
			padding: 16px;
		}
	}
</style>
