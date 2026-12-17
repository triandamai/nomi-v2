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
	const initial = () => form?.email ?? data.email;
	let email = $state(initial());
	const sent = $derived(form?.sent ? { email: form.sent, mailApp: form.mailApp ?? null } : null);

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

{#if sent}
	<AuthStep
		title={m.verify_title()}
		notice={m.forgot_sent_sub({ email: sent.email })}
		links={[
			{ label: m.auth_back_to_sign_in(), href: '/sign-in' },
			{ label: m.forgot_other_email(), href: '/forgot-password' },
		]}
	>
		{#if sent.mailApp}
			<Button
				href={sent.mailApp === 'gmail' ? 'https://mail.google.com/mail/u/0/#inbox' : 'https://outlook.live.com/mail/0/'}
				target="_blank"
				variant="secondary"
				size="lg"
				width="full"
			>
				{sent.mailApp === 'gmail' ? m.mail_open_gmail() : m.mail_open_outlook()}
			</Button>
		{/if}
		<p class="fp-quiet">{m.verify_spam()}</p>
	</AuthStep>
{:else}
	<AuthStep
		title={m.forgot_title()}
		subtitle={m.forgot_sub()}
		alert={form?.alert ? { title: sayAlert(form.alert) } : undefined}
		links={[{ label: m.auth_back_to_sign_in(), href: '/sign-in' }]}
	>
		<form class="fp-form" method="POST" novalidate {@attach attach}>
			<Input
				label={m.auth_email()}
				name="email"
				type="email"
				inputmode="email"
				autocomplete="email"
				enterkeyhint="send"
				maxlength={254}
				required
				placeholder={m.auth_email_placeholder()}
				bind:value={email}
				error={sayField(form?.fields?.email)}
			/>
			<Button type="submit" variant="primary" size="lg" width="full" loading={busy}>{m.forgot_submit()}</Button>
		</form>
	</AuthStep>
{/if}

<style>
	.fp-form {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	.fp-quiet {
		margin: 0;
		color: var(--nv-text-3);
		font-size: 13px;
	}
</style>
