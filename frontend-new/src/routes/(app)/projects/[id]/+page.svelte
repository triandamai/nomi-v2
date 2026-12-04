<script lang="ts">
	import WorkspacePage from './WorkspacePage.svelte';
	import PresentationStudio from './PresentationStudio.svelte';

	// A project opens where it's made: a web app in its workspace (Flow / Build), a presentation in
	// Presentation Studio (Flow / Presentation Studio — A deck from Sora).
	let { data } = $props();
</script>

{#if data.kind === 'presentation'}
	<PresentationStudio {data} />
{:else}
	<WorkspacePage {data} />
{/if}
