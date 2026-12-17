<script lang="ts">
	import { enhance } from '$app/forms';
	import type { Attachment } from 'svelte/attachments';
	import { sayAlert, sayField } from '$lib/auth/say';
	import { m } from '$lib/paraglide/messages';
	import AuthStep from '$lib/ui/blocks/AuthStep.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';

	let { data, form } = $props();
	let busy = $state(false);
	const expired = $derived(data.expired || Boolean(form?.expired));

	const attach: Attachment<HTMLFormElement> = (node) =>
		enhance(node, ({ cancel }) => {
			if (busy) return cancel();
			busy = true;
			return async ({ update }) => {
				await update({ reset: false });
				busy = false;
			};
		}).destroy;
</script>

{#if expired}
	<AuthStep title={m.reset_expired_title()} subtitle={m.reset_expired_sub()} links={[{ label: m.auth_back_to_sign_in(), href: '/sign-in' }]}>
		<Button href="/forgot-password" variant="primary" size="lg" width="full">{m.reset_new_link()}</Button>
	</AuthStep>
{:else}
	<AuthStep
		title={m.reset_title()}
		subtitle={m.reset_sub()}
		alert={form?.alert ? { title: sayAlert(form.alert) } : undefined}
		links={[{ label: m.auth_back_to_sign_in(), href: '/sign-in' }]}
	>
		<form class="rp-form" method="POST" novalidate {@attach attach}>
			<input type="hidden" name="token" value={data.token} />
			<Input
				label={m.reset_password()}
				name="password"
				type="password"
				autocomplete="new-password"
				enterkeyhint="next"
				required
				helper={m.register_password_help()}
				error={sayField(form?.fields.password)}
			/>
			<Input
				label={m.reset_confirm()}
				name="confirm"
				type="password"
				autocomplete="new-password"
				enterkeyhint="done"
				required
				error={sayField(form?.fields.confirm)}
			/>
			<Button type="submit" variant="primary" size="lg" width="full" loading={busy}>{m.reset_submit()}</Button>
		</form>
	</AuthStep>
{/if}

<style>
	.rp-form {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}
</style>
