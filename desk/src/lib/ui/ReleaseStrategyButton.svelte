<script lang="ts">
	import { CircleQuestionMark } from '@lucide/svelte';
	import IconButton from '$ds/actions/IconButton.svelte';
	import Tooltip from '$ds/overlays/Tooltip.svelte';
	import ReleaseStrategyModal from './ReleaseStrategyModal.svelte';

	let open = $state(false);
</script>

<Tooltip label="Release strategy">
	{#snippet children(tip)}
		<IconButton icon={CircleQuestionMark} label="Release strategy" variant="outline" onclick={() => (open = true)} {...tip} />
	{/snippet}
</Tooltip>

<ReleaseStrategyModal {open} onclose={() => (open = false)} />
