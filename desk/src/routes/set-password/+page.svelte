<script lang="ts">
	import { enhance } from '$app/forms';
	import Button from '$ds/actions/Button.svelte';
	import TextField from '$ds/inputs/TextField.svelte';
	import AuthCard from '$lib/ui/AuthCard.svelte';

	let { data, form } = $props();
	let busy = $state(false);
</script>

<svelte:head><title>Choose your password · Nomi Desk</title></svelte:head>

<AuthCard title="Choose your password" subtitle="You signed in with the team’s default password. Set your own for {data.email} to continue.">
	<form method="POST" class="flex flex-col gap-4" use:enhance={() => { busy = true; return async ({ update }) => { await update({ reset: false }); busy = false; }; }}>
		<TextField label="New password" name="password" type="password" autocomplete="new-password" required helper="At least 10 characters." />
		<TextField label="New password again" name="confirm" type="password" autocomplete="new-password" required />
		{#if form?.error}<p role="alert" class="text-caption text-danger">{form.error}</p>{/if}
		<Button type="submit" label="Save and continue" loading={busy} disabled={busy} />
	</form>
	<form method="POST" action="/logout" class="mt-3"><button class="text-caption text-text-3 hover:text-text">Sign out</button></form>
</AuthCard>
