<script lang="ts">
	import '$lib/ui/tokens.css';
	import { invalidateAll } from '$app/navigation';
	import { page } from '$app/state';
	import { m } from '$lib/paraglide/messages';
	import { getThemeContext, setThemeContext } from '$lib/themeContext';
	import DesignStudio from '$lib/design/DesignStudio.svelte';
	import type { PageData } from './$types';

	let { data }: { data: PageData } = $props();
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
	<DesignStudio
		sessionId={data.sessionId}
		directions={data.directions ?? null}
		previews={data.previews}
		feedback={data.feedback}
		approval={data.approval}
		wanted={data.wanted}
		initialCompact={data.phone}
		{backHref}
		onrefresh={() => invalidateAll()}
	/>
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
</style>
