<script lang="ts">
	// A teammate, small: initials in a square (like the design system's Avatar) and their name.
	let { name, nomi = false, hideName = false, size = 'sm' }: { name: string | null | undefined; nomi?: boolean; hideName?: boolean; size?: 'sm' | 'md' } = $props();
	const label = $derived(name || 'Unassigned');
	const initials = $derived(nomi ? 'N' : label.split(/\s+/).slice(0, 2).map((p) => p[0]?.toUpperCase() ?? '').join('') || '?');
</script>

<span class="relative inline-flex min-w-0 items-center gap-1.5" title={nomi ? `@nomibuild · ${label}` : label}>
	<span
		aria-hidden="true"
		class={[
			'inline-flex shrink-0 items-center justify-center rounded-xs border font-mono',
			size === 'md' ? 'size-6 text-label' : 'size-4.5 text-nano',
			nomi ? 'border-transparent bg-accent text-accent-ink' : name ? 'border-border-strong bg-surface-2 text-text-2' : 'border-dashed border-border-strong text-text-3',
		]}>{initials}</span
	>
	{#if !hideName}<span class={['min-w-0 truncate', name ? 'text-text-2' : 'text-text-3']}>{nomi ? `@nomibuild · ${label}` : label}</span>{:else}<span class="sr-only">{label}</span>{/if}
</span>
