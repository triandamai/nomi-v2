<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import { publishSteps, type PublishData } from '$lib/projects/publishSteps';
	import ProgressBlock from '$lib/ui/blocks/ProgressBlock.svelte';

	type Props = { title: string; elapsed: string; step?: string | null; preparing?: boolean; data?: PublishData };
	let { title, elapsed, step = null, preparing = false, data = 'relay' }: Props = $props();

	const steps = $derived(publishSteps(preparing ? 'preparing' : step, data));
</script>

<div class="pp-root">
	<ProgressBlock
		kind="task"
		agent="koda"
		{title}
		detail={preparing ? m.publish_preparing() : m.projects_deploy_sheet_time()}
		status="running"
		statusLabel={m.deploy_state_running()}
		eta={elapsed || undefined}
	/>
	{#if steps}
		<ProgressBlock kind="stepper" {steps} />
	{/if}
</div>

<style>
	.pp-root {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 8px;
	}
</style>
