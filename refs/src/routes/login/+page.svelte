<script lang="ts">
	import Input from '$lib/ui/primitives/Input.svelte';
	import AccountForm from '$refs/components/AccountForm.svelte';

	let { form } = $props();
</script>

<AccountForm title="Sora references" subtitle="Sign in with your Nomi team account." action="Sign in" problem={form?.problem}>
	<Input type="email" name="email" label="Email" autocomplete="username" value={form?.email ?? ''} required />
	<Input type="password" name="password" label="Password" autocomplete="current-password" required />
</AccountForm>
