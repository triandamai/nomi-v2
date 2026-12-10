<script lang="ts">
	type Props = {
		orientation?: 'horizontal' | 'vertical';
		class?: string;
	};
	let { orientation = 'horizontal', class: className }: Props = $props();
</script>

<div
	role="separator"
	aria-orientation={orientation}
	class={[orientation === 'horizontal' ? 'h-px w-full bg-border-subtle' : 'h-full w-px bg-border-subtle', className]}
></div>
