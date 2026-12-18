<script lang="ts">
	import '$lib/ui/tokens.css';
	import { m } from '$lib/paraglide/messages';
	import { getThemeContext } from '$lib/themeContext';
	import DesignStudio from '$lib/design/DesignStudio.svelte';
	import type { PageData } from './$types';

	let { data }: { data: PageData } = $props();
	const themeCtx = getThemeContext();
	const theme = $derived(themeCtx?.theme ?? data.theme ?? 'system');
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
	/>
</div>

<style>
	.ds-page {
		display: flex;
		width: 100%;
		height: 100dvh;
		min-height: 0;
		flex-direction: column;
		overflow: hidden;
	}
</style>
