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
	const method = $derived(form?.method ?? data.method);
	const password = $derived(method === 'password');
	const initial = () => form?.email ?? data.email;
	let email = $state(initial());

	function otherWay(typed: string): string {
		const params = new URLSearchParams();
		if (!password) params.set('with', 'password');
		if (data.redirectTo) params.set('redirect_to', data.redirectTo);
		if (typed.trim()) params.set('email', typed.trim());
		const query = params.toString();
		return query ? `/sign-in?${query}` : '/sign-in';
	}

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
	const lastUsed = $derived(
		data.lastUsed === 'google' && data.google
			? { method: 'google' as const, label: m.auth_last_google() }
			: data.lastUsed === 'email'
				? { method: 'email' as const, label: m.auth_last_email() }
				: undefined,
	);
	const links = $derived(
		password
			? [
					{ label: m.signin_use_code(), href: otherWay(email) },
					{ label: m.signin_forgot(), href: '/forgot-password' },
					data.waitlistActive ? { label: m.signin_join_waitlist(), href: '/waitlist' } : { label: m.signin_new(), href: withRedirect('/register', data.redirectTo) },
				]
			: data.waitlistActive
				? [{ label: m.signin_join_waitlist(), href: '/waitlist' }]
				: [],
	);
</script>

<AuthCard
	{method}
	copy={{
		title: password || data.waitlistActive ? m.signin_title() : m.signin_create_title(),
		subtitle: password ? m.signin_sub() : data.waitlistActive ? m.signin_beta_sub() : m.signin_create_sub(),
		email: m.auth_email(),
		emailPlaceholder: m.auth_email_placeholder(),
		password: m.auth_password(),
		submit: password ? m.signin_submit() : m.signin_continue_email(),
		submitting: password ? m.auth_signing_in() : m.auth_sending_code(),
		or: m.auth_or(),
	}}
	bind:email
	errors={{ email: sayField(form?.fields.email), password: sayField(form?.fields.password) }}
	{alert}
	notice={data.passwordChanged ? m.signin_reset_done() : data.accountClosed ? m.signin_account_closed() : undefined}
	google={data.google ? { label: m.auth_google(), action: '/auth/google', fields: { redirect_to: data.redirectTo ?? '' } } : undefined}
	{lastUsed}
	hidden={{ method }}
	{pending}
	googlePending={toGoogle}
	{links}
	{attach}
	ongoogle={() => (toGoogle = true)}
/>
