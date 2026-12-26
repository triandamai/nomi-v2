<script lang="ts">
	import Input from '$lib/ui/primitives/Input.svelte';
	import AccountForm from '$refs/components/AccountForm.svelte';

	let { data, form } = $props();
</script>

<AccountForm title="Sign in" subtitle={data.usesPortal ? 'Use your Portal email and password.' : 'Use your account for Sora references.'} action="Sign in" problem={form?.problem}>
	<Input type="email" name="email" label="Email" autocomplete="username" value={form?.email ?? ''} required />
	<Input type="password" name="password" label="Password" autocomplete="current-password" required />
</AccountForm>
