<!-- A deck in Presentation Studio: its title, size and version, and the actions at the end. -->
<script lang="ts">
	import StudioHeader from '$lib/ds/studio/StudioHeader.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
</script>

<StudioHeader title="Pitch deck for the bank" sub="12 slides · version 4">
	{#snippet actions()}<Button variant="secondary" label="Present" /><Button label="Approve v4" />{/snippet}
</StudioHeader>
