<script lang="ts">
	import { page } from '$app/state';
	import { learnIdFromParam } from '$lib/domain/learn';
	import { createLearnPage } from '$lib/ui/learn/create';
	import LearnTree from '$lib/ui/learn/LearnTree.svelte';

	let { data, children } = $props();
	const activeId = $derived(page.params.page ? learnIdFromParam(page.params.page) : null);
</script>

<div class="flex h-full min-h-0 bg-bg">
	<aside class="hidden w-62 shrink-0 border-r border-border lg:block">
		<LearnTree pages={data.learnPages} {activeId} canEdit={data.canEditLearn} oncreate={createLearnPage} />
	</aside>
	<div class="@container min-h-0 min-w-0 flex-1 overflow-y-auto" data-learn-scroller>
		{@render children()}
	</div>
</div>
