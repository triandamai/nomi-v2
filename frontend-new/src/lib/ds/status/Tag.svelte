<script lang="ts">
	let { kind, label }: { kind: 'go' | 'no-go' | 'neutral'; label: string } = $props();
</script>

<span
	class={[
		'inline-flex items-center rounded-full px-2.5 py-0.5 text-micro font-medium whitespace-nowrap select-none',
		kind === 'no-go' && 'bg-danger-bg text-danger',
		kind === 'go' && 'bg-accent-bg text-accent',
		kind === 'neutral' && 'bg-surface-2 text-text-2',
	]}>{label}</span
>
