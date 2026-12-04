<!-- Stepping through a deck. -->
<script lang="ts">
	import SlideNav from '$lib/ds/studio/SlideNav.svelte';
	let index = $state(2);
</script>

<SlideNav {index} count={12} onprev={() => (index -= 1)} onnext={() => (index += 1)} />
