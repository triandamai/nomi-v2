<!-- A 12-second video in three scenes, playing in its third. -->
<script lang="ts">
	import StudioPlayerControls from '$lib/ds/studio/StudioPlayerControls.svelte';
	let time = $state(7400);
	let playing = $state(true);
</script>

<StudioPlayerControls
	{time}
	duration={12000}
	{playing}
	scenes={[{ start: 0, duration: 3000 }, { start: 3000, duration: 4000 }, { start: 7000, duration: 5000 }]}
	spec="1080p · 30 fps"
	onplay={() => (playing = true)}
	onpause={() => (playing = false)}
	onrestart={() => (time = 0)}
	onseek={(ms) => (time = ms)}
	onfullscreen={() => {}}
/>
