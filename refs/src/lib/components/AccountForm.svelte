<script lang="ts">
	import type { Snippet } from 'svelte';
	import { enhance } from '$app/forms';
	import AuthStep from '$lib/ui/blocks/AuthStep.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import AuthShell from '$lib/ui/shells/AuthShell.svelte';

	type Props = { title: string; subtitle: string; action: string; problem?: string; children: Snippet };
	let { title, subtitle, action, problem, children }: Props = $props();

	let sending = $state(false);
</script>

<svelte:head><title>{title} · Sora references</title></svelte:head>

<AuthShell layout="centered" homeHref="/login" homeLabel="Sora references">
	<AuthStep {title} {subtitle} alert={problem ? { title: problem } : undefined}>
		<form
			method="POST"
			use:enhance={() => {
				sending = true;
				return async ({ update }) => {
					await update({ reset: false });
					sending = false;
				};
			}}
		>
			{@render children()}
			<Button type="submit" variant="primary" size="lg" width="full" loading={sending}>{action}</Button>
		</form>
	</AuthStep>
</AuthShell>

<style>
	form {
		display: flex;
		width: 100%;
		flex-direction: column;
		gap: 16px;
		text-align: start;
	}
</style>
