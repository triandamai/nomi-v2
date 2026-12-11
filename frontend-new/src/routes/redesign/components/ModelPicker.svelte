<script lang="ts">
	import ModelPickerBlock from '$lib/ui/blocks/ModelPicker.svelte';
	import { MODELS, type NomiRedesignStore } from '../store.svelte';

	type Props = {
		store: NomiRedesignStore;
		align?: 'start' | 'end';
	};
	let { store, align = 'start' }: Props = $props();
</script>

<ModelPickerBlock
	models={MODELS}
	selectedModel={store.selectedModel}
	selectedThinking={store.selectedThinking}
	{align}
	onSelectModel={(id) => (store.selectedModel = id)}
	onSelectThinking={(level) => (store.selectedThinking = level)}
	onManageKeys={() => store.openSettings()}
/>
