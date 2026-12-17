<script lang="ts">
	import WorkspacePage from './WorkspacePage.svelte';

	let { data } = $props();
</script>

{#if data.kind === 'presentation'}
	{#await import('./PresentationStudio.svelte') then { default: PresentationStudio }}
		<PresentationStudio {data} />
	{/await}
{:else if data.kind === 'video'}
	{#await import('./VideoStudio.svelte') then { default: VideoStudio }}
		<VideoStudio {data} />
	{/await}
{:else}
	<WorkspacePage {data} />
{/if}
