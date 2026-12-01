<script lang="ts">
	import lockup from './assets/logo-lockup.svg?raw';

	// The landing's lockup (Figma, Logo/Lockup), drawn in place so its wordmark takes the text colour
	// (`--lp-text`): the same ink on the light landing, and readable on the legal pages' dark theme.
	// The mark keeps its own colours.
	type Props = { width: number; height: number };
	let { width, height }: Props = $props();
	const svg = lockup.replace('fill="#1C1C1C"', 'fill="currentColor"').replace('<svg ', '<svg aria-hidden="true" focusable="false" ');
</script>

<span class="lockup" style:width="{width}px" style:height="{height}px">
	<!-- eslint-disable-next-line svelte/no-at-html-tags -- the app's own asset -->
	{@html svg}
</span>

<style>
	.lockup {
		display: block;
		color: var(--lp-text);
	}
	.lockup :global(svg) {
		width: 100%;
		height: 100%;
	}
</style>
