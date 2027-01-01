<script lang="ts">
	import { learnTitle } from '$lib/domain/learn';
	import LearnPageView from '$lib/ui/learn/LearnPageView.svelte';

	let { data } = $props();
</script>

<svelte:head><title>{learnTitle(data.lesson)} · Nomi Learn</title></svelte:head>

{#key data.lesson.id}
	<LearnPageView lesson={data.lesson} pages={data.learnPages} canEdit={data.canEditLearn} />
{/key}
