<script lang="ts">
	import { onMount } from 'svelte';
	import { Phone } from '@lucide/svelte';

	type Status = { meet: boolean; meetUrl: string | null; signIn: boolean; issuer: string; redirectUris: string[] };
	let status = $state<Status | null>(null);
	let failed = $state(false);

	onMount(async () => {
		try {
			const res = await fetch('/api/settings/calls');
			if (!res.ok) throw new Error();
			status = await res.json();
		} catch {
			failed = true;
		}
	});

	const ready = $derived(!!status?.meet && !!status?.signIn);
</script>

<section class="rounded-md border border-border bg-surface p-5">
	<div class="flex items-start gap-3">
		<span class={['inline-flex size-10 shrink-0 items-center justify-center rounded-sm', ready ? 'bg-accent-bg text-accent' : 'bg-surface-2 text-text-2']}>
			<Phone size={20} strokeWidth={1.75} />
		</span>
		<div class="min-w-0 flex-1">
			<h2 class="text-ui font-semibold">Calls in chat</h2>
			<p class="mt-1 text-caption leading-relaxed text-text-2">Voice and video calls in any channel or DM, run on the team’s own Meet server. Only Portal accounts can sign in to it.</p>
			{#if failed}
				<p class="mt-3 text-caption text-danger">Couldn’t load the call settings. Reload the page to try again.</p>
			{:else if !status}
				<div class="mt-3 h-12 animate-pulse rounded-sm bg-surface-2 motion-reduce:animate-none"></div>
			{:else}
				<dl class="mt-3 grid grid-cols-[140px_minmax(0,1fr)] gap-y-2 text-caption">
					<dt class="text-text-3">Meet server</dt>
					<dd class={status.meet ? 'text-text' : 'text-warning'}>
						{#if status.meet}<span class="font-mono">{status.meetUrl}</span>{:else}Not set up: set <span class="font-mono">MEET_URL</span>, <span class="font-mono">MEET_APP_CLIENT_ID</span> and <span class="font-mono">MEET_APP_CLIENT_SECRET</span>{/if}
					</dd>
					<dt class="text-text-3">Portal sign-in</dt>
					<dd class={status.signIn ? 'text-text' : 'text-warning'}>
						{#if status.signIn}Ready · issuer <span class="font-mono">{status.issuer}</span>{:else}Not set up: set <span class="font-mono">DESK_OIDC_CLIENT_ID</span>, <span class="font-mono">DESK_OIDC_CLIENT_SECRET</span>, <span class="font-mono">DESK_OIDC_REDIRECT_URIS</span> and <span class="font-mono">DESK_OIDC_PRIVATE_KEY</span>{/if}
					</dd>
					{#if status.redirectUris.length}
						<dt class="text-text-3">Return address</dt>
						<dd class="font-mono break-all text-text-2">{status.redirectUris.join(', ')}</dd>
					{/if}
				</dl>
				<p class="mt-3 text-caption text-text-3">{ready ? 'Calls are on. Everyone sees a Call button in chat.' : 'The Call button stays hidden until both are set. infra/meet/README.md has the steps.'}</p>
			{/if}
		</div>
	</div>
</section>
