<script lang="ts">
	// A teammate, small: initials in a square (like the design system's Avatar) and their name.
	import { page } from '$app/state';
	import type { Member } from '$lib/domain/types';
	let { name, nomi = false, hideName = false, size = 'sm', src }: { name: string | null | undefined; nomi?: boolean; hideName?: boolean; size?: 'sm' | 'md' | 'lg'; src?: string | null } = $props();
	const avatar = $derived(nomi ? null : (src ?? ((page.data.ws?.members as Member[] | undefined)?.find((m) => m.name === name)?.avatarUrl ?? null)));
	const label = $derived(name || 'Unassigned');
	const initials = $derived(nomi ? 'N' : label.split(/\s+/).slice(0, 2).map((p) => p[0]?.toUpperCase() ?? '').join('') || '?');
</script>

<span class="relative inline-flex min-w-0 items-center gap-1.5" title={nomi ? `@nomibuild · ${label}` : label}>
	{#if avatar}
		<img src={avatar} alt="" aria-hidden="true" class={['shrink-0 rounded-xs border border-border-strong object-cover', size === 'lg' ? 'size-16' : size === 'md' ? 'size-6' : 'size-4.5']} />
	{:else}
		<span
			aria-hidden="true"
			class={[
				'inline-flex shrink-0 items-center justify-center rounded-xs border font-mono',
				size === 'lg' ? 'size-16 text-heading' : size === 'md' ? 'size-6 text-label' : 'size-4.5 text-nano',
				nomi ? 'border-transparent bg-accent text-accent-ink' : name ? 'border-border-strong bg-surface-2 text-text-2' : 'border-dashed border-border-strong text-text-3',
			]}>{initials}</span
		>
	{/if}
	{#if !hideName}<span class={['min-w-0 truncate', name ? 'text-text-2' : 'text-text-3']}>{nomi ? `@nomibuild · ${label}` : label}</span>{:else}<span class="sr-only">{label}</span>{/if}
</span>
