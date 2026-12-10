<script lang="ts">
	import OnboardingFlow from '$lib/ui/blocks/OnboardingFlow.svelte';
	import type { NomiRedesignStore } from '../store.svelte';

	type Props = { store: NomiRedesignStore };
	let { store }: Props = $props();
</script>

<div class="ob-page" data-nv-scroll>
	<div class="ob-wash" data-nv-aura-backdrop aria-hidden="true"></div>
	<OnboardingFlow
		oncomplete={({ workspaceName }) => {
			store.activeWorkspace = workspaceName;
			store.toast('Workspace ready', workspaceName);
			store.openHome();
		}}
	/>
</div>

<style>
	.ob-page {
		position: relative;
		isolation: isolate;
		display: flex;
		min-height: 0;
		flex: 1;
		align-items: center;
		justify-content: center;
		padding: 24px 16px;
		overflow-y: auto;
	}

	.ob-wash {
		position: absolute;
		inset: 0;
		opacity: var(--nv-aura-wash-opacity);
		pointer-events: none;
		z-index: -1;
	}
</style>
