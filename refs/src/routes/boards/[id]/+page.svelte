<script lang="ts">
	import BoardEditor from '$refs/components/BoardEditor.svelte';

	let { data } = $props();
</script>

{#key data.board.id}<BoardEditor board={data.board} wall={data} />{/key}
