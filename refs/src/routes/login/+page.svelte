<script lang="ts">
	import AuthStep from '$lib/ui/blocks/AuthStep.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import AuthShell from '$lib/ui/shells/AuthShell.svelte';
	import AccountForm from '$refs/components/AccountForm.svelte';

	const TITLE = 'Sora references';

	let { data, form } = $props();
</script>

<svelte:head>
	{#if data.portal}<title>{TITLE}</title>{/if}
</svelte:head>

{#if data.portal}
	<AuthShell layout="centered" homeHref="/login" homeLabel={TITLE}>
		<AuthStep title={TITLE} alert={data.portal.problem ? { title: data.portal.problem } : undefined} links={[{ href: data.portal.passwordAddress, label: 'Use a password' }]}>
			<Button href={data.portal.address} variant="primary" size="lg" width="full">Continue with Portal</Button>
		</AuthStep>
	</AuthShell>
{:else}
	<AccountForm title={TITLE} subtitle="Sign in with your Nomi team account." action="Sign in" problem={form?.problem}>
		<Input type="email" name="email" label="Email" autocomplete="username" value={form?.email ?? ''} required />
		<Input type="password" name="password" label="Password" autocomplete="current-password" required />
	</AccountForm>
{/if}
