<!-- The deck's list: the current slide marked. -->
<script lang="ts">
	import SlideThumb from '$lib/ds/studio/SlideThumb.svelte';
	let current = $state(2);
</script>

<div class="flex flex-col gap-0.5">
	{#each ['Warung Bu Sri', 'The morning queue', 'The menu'] as title, index (title)}
		<SlideThumb number={index + 1} {title} current={index === current} onpick={() => (current = index)}>
			{#snippet slide()}<span class="flex size-full items-end bg-surface-2 p-1.5 text-micro text-text-2">{title}</span>{/snippet}
		</SlideThumb>
	{/each}
</div>
