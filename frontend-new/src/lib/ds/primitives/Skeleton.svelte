<script lang="ts">
	type Props = {
		shape?: 'line' | 'block' | 'circle';
		class?: string;
	};
	let { shape = 'line', class: className }: Props = $props();
</script>

<div
	aria-hidden="true"
	class={[
		'shimmer',
		shape === 'line' && 'h-3.5 w-full rounded-xs',
		shape === 'block' && 'h-24 w-full rounded-md',
		shape === 'circle' && 'size-9 rounded-full',
		className,
	]}
></div>
