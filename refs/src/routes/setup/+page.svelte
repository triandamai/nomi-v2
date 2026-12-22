<script lang="ts">
	import Input from '$lib/ui/primitives/Input.svelte';
	import AccountForm from '$refs/components/AccountForm.svelte';

	let { form } = $props();
</script>

<AccountForm title="Set up the library" subtitle="The first account is the admin." action="Create account" problem={form?.problem}>
	<Input name="name" label="Name" autocomplete="name" value={form?.name ?? ''} required />
	<Input type="email" name="email" label="Email" autocomplete="username" value={form?.email ?? ''} required />
	<Input type="password" name="password" label="Password" helper="At least 10 characters." autocomplete="new-password" required />
	<Input type="password" name="token" label="Setup token" helper="From the server settings." autocomplete="off" required />
</AccountForm>
