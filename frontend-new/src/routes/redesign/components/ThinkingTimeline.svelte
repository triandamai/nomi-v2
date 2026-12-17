<script lang="ts">
	import ThinkingTimelineBlock from '$lib/ui/blocks/ThinkingTimeline.svelte';
	import type { ActivityItem } from '../store.svelte';

	type Props = {
		elapsed?: string;
		steps: ActivityItem[];
		defaultOpen?: boolean;
		working?: boolean;
	};
	let { elapsed = '4s', steps, defaultOpen = false, working = false }: Props = $props();
</script>

<ThinkingTimelineBlock {elapsed} {steps} {defaultOpen} {working} />
