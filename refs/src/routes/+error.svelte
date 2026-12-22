<script lang="ts">
	import { page } from '$app/state';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Quiet from '$refs/components/Quiet.svelte';
</script>

<svelte:head><title>Not here · Sora references</title></svelte:head>

<main>
	<Quiet line={page.error?.message ?? 'Something went wrong.'} heading>
		<Button href="/" size="sm">Back to the library</Button>
	</Quiet>
</main>

<style>
	main {
		display: flex;
		min-height: 100dvh;
	}
</style>
