<script lang="ts" module>
	export type Tone = 'go' | 'info' | 'warn' | 'stop' | 'muted';
</script>

<script lang="ts">
	// A state, in small mono capitals like the design system's Tag, with a dot so it never relies on colour alone.
	let { tone = 'muted', label }: { tone?: Tone; label: string } = $props();
</script>

<span
	class={[
		'inline-flex h-4.5 w-fit shrink-0 items-center gap-1 rounded-xs px-1.5 font-mono text-label tracking-label whitespace-nowrap uppercase',
		tone === 'go' && 'bg-accent-bg text-accent',
		tone === 'info' && 'bg-surface-2 text-text',
		tone === 'warn' && 'bg-warning-bg text-warning',
		tone === 'stop' && 'bg-danger-bg text-danger',
		tone === 'muted' && 'bg-surface-2 text-text-3',
	]}
>
	<span aria-hidden="true" class="size-1.25 rounded-full bg-current"></span>{label}
</span>
