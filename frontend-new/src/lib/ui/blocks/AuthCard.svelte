<script lang="ts">
	import type { Attachment } from 'svelte/attachments';
	import Button from '../primitives/Button.svelte';
	import Input from '../primitives/Input.svelte';
	import AuthStep, { type AuthStepAlert, type AuthStepLink } from './AuthStep.svelte';

	export type AuthMethod = 'code' | 'password';

	export type AuthCardCopy = {
		title: string;
		subtitle: string;
		email: string;
		emailPlaceholder: string;
		password: string;
		submit: string;
		submitting: string;
		or: string;
	};

	export type AuthCardGoogle = {
		label: string;
		action: string;
		fields: Record<string, string>;
	};

	export type AuthCardLink = AuthStepLink;

	type Props = {
		method: AuthMethod;
		copy: AuthCardCopy;
		email?: string;
		errors?: { email?: string; password?: string };
		alert?: AuthStepAlert;
		notice?: string;
		google?: AuthCardGoogle;
		lastUsed?: { method: 'google' | 'email'; label: string };
		hidden?: Record<string, string>;
		pending?: boolean;
		googlePending?: boolean;
		links?: AuthCardLink[];
		attach?: Attachment<HTMLFormElement>;
		ongoogle?: () => void;
	};

	let {
		method,
		copy,
		email = $bindable(''),
		errors = {},
		alert,
		notice,
		google,
		lastUsed,
		hidden = {},
		pending = false,
		googlePending = false,
		links = [],
		attach,
		ongoogle,
	}: Props = $props();

	const emailFirst = $derived(lastUsed?.method === 'email' || !google);
</script>

{#snippet googleForm()}
	{#if google}
		<form class="ac-google" method="POST" action={google.action} onsubmit={() => ongoogle?.()}>
			{#each Object.entries(google.fields) as [field, fieldValue] (field)}
				<input type="hidden" name={field} value={fieldValue} />
			{/each}
			<Button type="submit" variant="secondary" size="lg" width="full" loading={googlePending}>
				{#if !googlePending}
					<svg class="ac-g" viewBox="0 0 48 48" width="16" height="16" aria-hidden="true">
						<path
							fill="#FFC107"
							d="M43.6 20.1H42V20H24v8h11.3c-1.6 4.7-6.1 8-11.3 8-6.6 0-12-5.4-12-12s5.4-12 12-12c3.1 0 5.8 1.2 8 3l5.7-5.7C34 6.1 29.3 4 24 4 13 4 4 13 4 24s9 20 20 20 20-9 20-20c0-1.3-.1-2.6-.4-3.9z"
						/>
						<path fill="#FF3D00" d="m6.3 14.7 6.6 4.8C14.7 15.1 19 12 24 12c3.1 0 5.8 1.2 8 3l5.7-5.7C34 6.1 29.3 4 24 4 16.3 4 9.7 8.3 6.3 14.7z" />
						<path fill="#4CAF50" d="M24 44c5.2 0 9.9-2 13.4-5.2l-6.2-5.2A11.9 11.9 0 0 1 24 36c-5.2 0-9.6-3.3-11.3-8l-6.5 5C9.5 39.6 16.2 44 24 44z" />
						<path fill="#1976D2" d="M43.6 20.1H42V20H24v8h11.3a12 12 0 0 1-4.1 5.6l6.2 5.2C37 39.2 44 34 44 24c0-1.3-.1-2.6-.4-3.9z" />
					</svg>
				{/if}
				<span>{google.label}</span>
			</Button>
			{#if lastUsed?.method === 'google'}<p class="ac-last">{lastUsed.label}</p>{/if}
		</form>
	{/if}
{/snippet}

{#snippet emailForm()}
	<form class="ac-form" method="POST" novalidate {@attach attach}>
		{#each Object.entries(hidden) as [field, fieldValue] (field)}
			<input type="hidden" name={field} value={fieldValue} />
		{/each}
		<Input
			label={copy.email}
			name="email"
			type="email"
			inputmode="email"
			autocomplete={method === 'password' ? 'username' : 'email'}
			enterkeyhint={method === 'password' ? 'next' : 'go'}
			maxlength={254}
			required
			placeholder={copy.emailPlaceholder}
			bind:value={email}
			error={errors.email}
		/>
		{#if method === 'password'}
			<Input label={copy.password} name="password" type="password" autocomplete="current-password" enterkeyhint="go" required error={errors.password} />
		{/if}
		<Button type="submit" variant="primary" size="lg" width="full" loading={pending}>
			<span>{pending ? copy.submitting : copy.submit}</span>
		</Button>
		{#if lastUsed?.method === 'email'}<p class="ac-last">{lastUsed.label}</p>{/if}
	</form>
{/snippet}

<AuthStep title={copy.title} subtitle={copy.subtitle} mood={pending || googlePending ? 'thinking' : 'happy'} {notice} {alert} {links}>
	{#if emailFirst}
		{@render emailForm()}
		{#if google}
			<div class="ac-sep" aria-hidden="true"><span>{copy.or}</span></div>
			{@render googleForm()}
		{/if}
	{:else}
		{@render googleForm()}
		<div class="ac-sep" aria-hidden="true"><span>{copy.or}</span></div>
		{@render emailForm()}
	{/if}
</AuthStep>

<style>
	.ac-form,
	.ac-google {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.ac-google {
		gap: 6px;
	}

	.ac-g {
		flex-shrink: 0;
	}

	.ac-last {
		margin: 0;
		color: var(--nv-accent-text);
		font-size: 12px;
	}

	.ac-sep {
		display: flex;
		align-items: center;
		gap: 10px;
		color: var(--nv-text-3);
		font-size: 11.5px;
	}

	.ac-sep::before,
	.ac-sep::after {
		content: '';
		flex: 1;
		height: 1px;
		background: var(--nv-border);
	}
</style>
