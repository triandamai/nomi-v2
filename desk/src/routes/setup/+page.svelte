<script lang="ts">
	import { untrack } from 'svelte';
	import { enhance } from '$app/forms';
	import Button from '$ds/actions/Button.svelte';
	import TextField from '$ds/inputs/TextField.svelte';
	import AuthCard from '$lib/ui/AuthCard.svelte';
	import Select from '$lib/ui/Select.svelte';

	let { data, form } = $props();
	let busy = $state(false);
	let memberId = $state(untrack(() => String(form?.memberId ?? data.members[0]?.id ?? '')));
</script>

<svelte:head><title>Set up · Nomi Desk</title></svelte:head>

<AuthCard title="Set up Nomi Desk" subtitle="You’re the first one here, so you become the admin. Afterwards you invite the rest of the team.">
	<form method="POST" class="flex flex-col gap-4" use:enhance={() => { busy = true; return async ({ update }) => { await update({ reset: false }); busy = false; }; }}>
		<TextField label="Setup token" name="token" type="password" mono required helper="The DESK_SETUP_TOKEN value from the server." />
		<Select label="Who are you?" name="memberId" bind:value={memberId} options={data.members.map((m) => ({ value: String(m.id), label: m.name }))} />
		<TextField label="Work email" name="email" type="email" autocomplete="email" placeholder="you@{data.domain}" required value={form?.email ?? ''} />
		<TextField label="Password" name="password" type="password" autocomplete="new-password" required helper="At least 10 characters." />
		{#if form?.error}<p role="alert" class="text-caption text-danger">{form.error}</p>{/if}
		<Button type="submit" label="Create admin account" loading={busy} disabled={busy} />
	</form>
</AuthCard>
