<script lang="ts">
	import { enhance } from '$app/forms';
	import type { Attachment } from 'svelte/attachments';
	import { withRedirect } from '$lib/auth/redirects';
	import { sayAlert, sayField, sayGoogle } from '$lib/auth/say';
	import { m } from '$lib/paraglide/messages';
	import AuthCard from '$lib/ui/blocks/AuthCard.svelte';
	import type { SubmitFunction } from './$types';

	let { data, form } = $props();

	let pending = $state(false);
	let toGoogle = $state(false);
	let lost = $state<'offline' | 'failed' | null>(null);
	const initial = () => form?.email ?? data.email;
	let email = $state(initial());

	const submit: SubmitFunction = ({ cancel }) => {
		if (pending) return cancel();
		pending = true;
		lost = null;
		return async ({ result, update }) => {
			if (result.type === 'error') {
				lost = navigator.onLine ? 'failed' : 'offline';
				pending = false;
				return;
			}
			await update({ reset: false });
			pending = false;
		};
	};
	const attach: Attachment<HTMLFormElement> = (node) => enhance(node, submit).destroy;

	const alert = $derived.by(() => {
		if (lost === 'offline') return { title: m.auth_offline() };
		if (lost === 'failed') return { title: m.signin_failed() };
		if (form?.alert) return { title: sayAlert(form.alert) };
		if (data.googleError) return { title: sayGoogle(data.googleError) };
		return undefined;
	});
</script>

<AuthCard
	method="code"
	copy={{
		title: m.register_title(),
		subtitle: data.invite ? m.register_sub_invite() : m.register_sub(),
		email: m.auth_email(),
		emailPlaceholder: m.auth_email_placeholder(),
		password: m.auth_password(),
		submit: m.register_submit(),
		submitting: m.auth_sending_code(),
		or: m.auth_or(),
	}}
	bind:email
	errors={{ email: sayField(form?.fields.email) }}
	{alert}
	google={data.google ? { label: m.auth_google(), action: '/auth/google', fields: { redirect_to: data.redirectTo ?? '' } } : undefined}
	lastUsed={data.lastUsed === 'google' && data.google ? { method: 'google', label: m.auth_last_google() } : undefined}
	{pending}
	googlePending={toGoogle}
	links={[{ label: m.register_have_account(), href: withRedirect('/sign-in', data.redirectTo) }]}
	{attach}
	ongoogle={() => (toGoogle = true)}
/>
