<script lang="ts">
	import { enhance } from '$app/forms';
	import Button from '$ds/actions/Button.svelte';
	import TextField from '$ds/inputs/TextField.svelte';
	import AuthCard from '$lib/ui/AuthCard.svelte';

	let { data, form } = $props();
	let busy = $state(false);
</script>

<svelte:head><title>Join · Nomi Desk</title></svelte:head>

{#if data.invite}
	<AuthCard title="Join Nomi Desk" subtitle="Set a password for {data.invite.email}.">
		<form method="POST" class="flex flex-col gap-4" use:enhance={() => { busy = true; return async ({ update }) => { await update({ reset: false }); busy = false; }; }}>
			<TextField label="Your name" name="name" autocomplete="name" value={data.invite.name ?? ''} />
			<TextField label="Password" name="password" type="password" autocomplete="new-password" required helper="At least 10 characters." />
			<TextField label="Password again" name="confirm" type="password" autocomplete="new-password" required />
			{#if form?.error}<p role="alert" class="text-caption text-danger">{form.error}</p>{/if}
			<Button type="submit" label="Join" loading={busy} disabled={busy} />
		</form>
	</AuthCard>
{:else}
	<AuthCard title="This invite has expired" subtitle="Invite links work once, for 7 days. Ask an admin to send you a new one.">
		<Button href="/login" variant="secondary" label="Go to sign in" />
	</AuthCard>
{/if}
