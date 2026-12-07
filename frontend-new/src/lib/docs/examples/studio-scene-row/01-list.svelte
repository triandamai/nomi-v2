<!-- The video's scenes: the one playing marked. -->
<script lang="ts">
	import StudioSceneRow from '$lib/ds/studio/StudioSceneRow.svelte';
	const scenes = [
		{ at: '00:00', name: 'Intro', length: '3s' },
		{ at: '00:03', name: 'The stall', length: '4s' },
		{ at: '00:07', name: 'Pre-order', length: '5s' },
	];
	let current = $state(2);
</script>

<div class="flex w-55 flex-col gap-0.5">
	{#each scenes as scene, index (scene.name)}
		<StudioSceneRow number={index + 1} {...scene} current={index === current} onpick={() => (current = index)} />
	{/each}
</div>
