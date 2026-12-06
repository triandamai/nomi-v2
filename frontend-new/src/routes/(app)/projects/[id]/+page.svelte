<script lang="ts">
	import WorkspacePage from './WorkspacePage.svelte';
	import PresentationStudio from './PresentationStudio.svelte';
	import VideoStudio from './VideoStudio.svelte';

	// A project opens where it's made: a web app in its workspace (Flow / Build), a presentation in
	// Presentation Studio (Flow / Presentation Studio — A deck from Sora), a video in Video Maker Studio
	// (Flow / Video Maker Studio — A video from Sora).
	let { data } = $props();
</script>

{#if data.kind === 'presentation'}
	<PresentationStudio {data} />
{:else if data.kind === 'video'}
	<VideoStudio {data} />
{:else}
	<WorkspacePage {data} />
{/if}
