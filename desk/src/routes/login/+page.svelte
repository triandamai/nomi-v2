<script lang="ts">
	import { untrack } from 'svelte';
	import { enhance } from '$app/forms';
	import Button from '$ds/actions/Button.svelte';
	import TextField from '$ds/inputs/TextField.svelte';
	import AuthCard from '$lib/ui/AuthCard.svelte';

	let { data, form } = $props();
	let busy = $state(false);
	// Starts from what was typed before a failed attempt, then belongs to the field.
	let email = $state(untrack(() => form?.email ?? ''));
	let password = $state('');
</script>

<svelte:head><title>Sign in · Nomi Desk</title></svelte:head>

<AuthCard title="Sign in" subtitle="The team’s content and launch workspace.">
	<form
		method="POST"
		class="flex flex-col gap-4"
		use:enhance={() => {
			busy = true;
			return async ({ update }) => {
				await update({ reset: false });
				busy = false;
			};
		}}
	>
		<TextField label="Work email" name="email" type="email" autocomplete="email" placeholder="you@{data.domain}" required bind:value={email} />
		<TextField label="Password" name="password" type="password" autocomplete="current-password" required bind:value={password} />
		{#if form?.error}<p role="alert" class="text-caption text-danger">{form.error}</p>{/if}
		<Button type="submit" label={busy ? 'Signing in…' : 'Sign in'} loading={busy} disabled={busy} />
		{#if data.firstTime}
			<p class="text-caption text-text-3">First time here? Use your @{data.domain} email and the team’s default password, then choose your own.</p>
		{:else}
			<p class="text-caption text-text-3">No account yet? Ask an admin for an invite link.</p>
		{/if}
	</form>
</AuthCard>
