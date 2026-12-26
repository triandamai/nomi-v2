<script lang="ts">
	import AuthStep from '$lib/ui/blocks/AuthStep.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import AuthShell from '$lib/ui/shells/AuthShell.svelte';
	import AccountForm from '$refs/components/AccountForm.svelte';

	let { data, form } = $props();
</script>

<svelte:head><title>Invite · Sora references</title></svelte:head>

{#if data.email}
	<AccountForm title="Join the library" subtitle="You are joining as {data.email}." action="Create account" problem={form?.problem}>
		<Input name="name" label="Name" autocomplete="name" value={form?.name ?? ''} required />
		<Input type="password" name="password" label="Password" helper="At least 10 characters." autocomplete="new-password" required />
	</AccountForm>
{:else}
	<AuthShell layout="centered" homeHref="/login" homeLabel="Sora references">
		<AuthStep title="This invite no longer works" subtitle="It is used or too old. Ask an admin for a new link." links={[{ label: 'Sign in', href: '/login' }]} />
	</AuthShell>
{/if}
