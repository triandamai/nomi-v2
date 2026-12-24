<script lang="ts">
	import '$lib/ui/tokens.css';
	import { onMount } from 'svelte';
	import { invalidateAll } from '$app/navigation';
	import { page } from '$app/state';
	import { m } from '$lib/paraglide/messages';
	import { getThemeContext, setThemeContext } from '$lib/themeContext';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import type { PageData } from './$types';

	type StudioComponent = typeof import('$lib/design/DesignStudio.svelte').default;

	let { data }: { data: PageData } = $props();
	let DesignStudio = $state.raw<StudioComponent | null>(null);
	let studioFailed = $state(false);
	onMount(async () => {
		try {
			DesignStudio = (await import('$lib/design/DesignStudio.svelte')).default;
		} catch {
			studioFailed = true;
		}
	});
	const themeCtx = getThemeContext();
	let systemLight = $state(false);
	$effect(() => {
		if (typeof window === 'undefined') return;
		const mq = window.matchMedia('(prefers-color-scheme: light)');
		systemLight = mq.matches;
		const onChange = (event: MediaQueryListEvent) => (systemLight = event.matches);
		mq.addEventListener('change', onChange);
		return () => mq.removeEventListener('change', onChange);
	});
	const rawTheme = $derived(themeCtx?.theme ?? data.theme ?? 'system');
	const theme = $derived<'dark' | 'light'>(
		rawTheme === 'light' || rawTheme === 'dark' ? rawTheme : systemLight ? 'light' : 'dark',
	);
	setThemeContext({
		get theme() {
			return theme;
		},
		changeTheme: (next) => themeCtx?.changeTheme(next),
	});
	const SAFE_ID = /^[a-zA-Z0-9_-]+$/;
	const projectParam = $derived(page.url.searchParams.get('project') ?? '');
	const backHref = $derived(
		projectParam && SAFE_ID.test(projectParam)
			? `/projects/${encodeURIComponent(projectParam)}`
			: `/chat/${encodeURIComponent(data.sessionId)}`,
	);
</script>

<svelte:head><title>{m.studio_title()} · {m.app_name()}</title></svelte:head>

<div class="ds-page" data-nv-root data-theme={theme}>
	{#if DesignStudio}
		<DesignStudio
			sessionId={data.sessionId}
			directions={data.directions ?? null}
			previews={data.previews}
			feedback={data.feedback}
			approval={data.approval}
			appExists={data.app_exists}
			wanted={data.wanted}
			initialCompact={data.phone}
			{backHref}
			onrefresh={() => invalidateAll()}
		/>
	{:else if studioFailed}
		<div class="ds-page-failed">
			<StateBanner kind="error" title={m.studio_pen_failed_title()} actionLabel={m.workspace_reload()} onAction={() => window.location.reload()} />
		</div>
	{:else}
		<div class="ds-page-loading" aria-busy="true" aria-label={m.studio_title()} role="region">
			<div class="ds-page-canvas">
				<Skeleton shape="card" height="100%" />
			</div>
			<div class="ds-page-rail">
				<Skeleton width="48%" />
				<Skeleton shape="card" height="96px" />
				<Skeleton width="72%" height="12px" />
				<Skeleton width="56%" height="12px" />
			</div>
		</div>
	{/if}
</div>

<style>
	.ds-page {
		box-sizing: border-box;
		display: flex;
		width: 100%;
		max-width: 100%;
		min-width: 0;
		height: 100dvh;
		min-height: 0;
		flex-direction: column;
		overflow: hidden;
		background: var(--nv-bg);
		color: var(--nv-text);
		padding-top: env(safe-area-inset-top, 0px);
		padding-bottom: env(safe-area-inset-bottom, 0px);
	}

	.ds-page-failed {
		width: min(480px, 100%);
		box-sizing: border-box;
		margin: auto;
		padding: 16px;
	}

	.ds-page-loading {
		display: flex;
		flex: 1;
		min-height: 0;
	}

	.ds-page-canvas {
		box-sizing: border-box;
		flex: 1;
		min-width: 0;
		padding: 24px;
	}

	.ds-page-rail {
		box-sizing: border-box;
		display: flex;
		width: 364px;
		flex-shrink: 0;
		flex-direction: column;
		gap: 16px;
		padding: 16px;
		border-left: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	@media (max-width: 1023px) {
		.ds-page-loading {
			flex-direction: column;
		}

		.ds-page-canvas {
			padding: 16px;
		}

		.ds-page-rail {
			width: 100%;
			flex: 0 0 38%;
			border-top: 1px solid var(--nv-border);
			border-left: 0;
		}
	}

	@media (max-width: 640px) {
		.ds-page-rail {
			display: none;
		}
	}
</style>
