<script lang="ts">
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Button from '../primitives/Button.svelte';
	import Input from '../primitives/Input.svelte';

	type AuthMode = 'signin' | 'register' | 'reset';

	type Props = {
		mode?: AuthMode;
		email?: string;
		password?: string;
		onsubmit?: (payload: { mode: AuthMode; email: string }) => void;
		onGoogle?: () => void;
	};

	let {
		mode = $bindable<AuthMode>('signin'),
		email = $bindable(''),
		password = $bindable(''),
		onsubmit,
		onGoogle,
	}: Props = $props();

	let emailErr = $state('');
	let passwordErr = $state('');

	function submit(event: SubmitEvent) {
		event.preventDefault();
		emailErr = '';
		passwordErr = '';
		if (!email.trim() || !email.includes('@')) {
			emailErr = 'Enter a valid email address';
			return;
		}
		if (mode !== 'reset' && password.length < 8) {
			passwordErr = 'Use at least 8 characters';
			return;
		}
		onsubmit?.({ mode, email: email.trim() });
	}
</script>

<div class="ac-wrap">
	<div class="ac-aura" data-nv-aura-backdrop aria-hidden="true"></div>
	<div class="ac-card">
		<div class="ac-brand">
			<Mascot agent="nomi" size={32} live mood="happy" />
			<h2 class="ac-title">
				{mode === 'signin' ? 'Sign in to Nomi' : mode === 'register' ? 'Create your workspace' : 'Reset password'}
			</h2>
			<p class="ac-sub">
				{mode === 'reset' ? 'We will send a 6-digit code to your inbox.' : 'Your crew, apps, and exported repos stay yours.'}
			</p>
		</div>

		{#if mode !== 'reset'}
			<Button variant="secondary" class="ac-full" onclick={() => onGoogle?.()}>
				<span>Continue with Google</span>
			</Button>
			<div class="ac-sep" aria-hidden="true">
				<span>or email</span>
			</div>
		{/if}

		<form class="ac-form" novalidate onsubmit={submit}>
			<Input
				label="Email"
				name="email"
				type="email"
				autocomplete="email"
				placeholder="budi@warungkopi.id"
				bind:value={email}
				error={emailErr}
			/>

			{#if mode !== 'reset'}
				<Input
					label="Password"
					name="password"
					type="password"
					autocomplete={mode === 'signin' ? 'current-password' : 'new-password'}
					placeholder="Minimum 8 characters"
					bind:value={password}
					error={passwordErr}
				/>
			{/if}

			<Button type="submit" variant="primary" class="ac-full">
				<span>{mode === 'signin' ? 'Sign in' : mode === 'register' ? 'Create account' : 'Send code'}</span>
			</Button>
		</form>

		<div class="ac-foot">
			{#if mode === 'signin'}
				<button type="button" class="ac-link" onclick={() => (mode = 'reset')}>Forgot password?</button>
				<button type="button" class="ac-link" onclick={() => (mode = 'register')}>Create account</button>
			{:else}
				<button type="button" class="ac-link" onclick={() => (mode = 'signin')}>Back to sign in</button>
			{/if}
		</div>
	</div>
</div>

<style>
	.ac-wrap {
		position: relative;
		isolation: isolate;
		display: flex;
		width: 100%;
		justify-content: center;
		padding: 20px 14px;
		overflow: hidden;
		border-radius: 16px;
		background: var(--nv-bg);
	}

	.ac-aura {
		position: absolute;
		inset: -24px;
		opacity: var(--nv-aura-wash-opacity);
		pointer-events: none;
		z-index: -1;
	}

	.ac-card {
		display: flex;
		width: 100%;
		max-width: 380px;
		flex-direction: column;
		gap: 16px;
		padding: 24px 22px;
		border-radius: 16px;
		border: 1px solid transparent;
		background: var(--nv-surface);
		box-shadow: var(--nv-panel-shadow);
	}

	.ac-brand {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 8px;
		text-align: center;
	}

	.ac-title {
		margin: 4px 0 0;
		font-size: 19px;
		font-weight: 600;
		letter-spacing: -0.02em;
		text-wrap: balance;
	}

	.ac-sub {
		margin: 0;
		font-size: 13px;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.ac-sep {
		display: flex;
		align-items: center;
		gap: 10px;
		font-size: 11.5px;
		color: var(--nv-text-3);
	}

	.ac-sep::before,
	.ac-sep::after {
		content: '';
		flex: 1;
		height: 1px;
		background: var(--nv-border);
	}

	.ac-form {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	:global(.ac-full) {
		width: 100%;
	}

	.ac-foot {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
	}

	.ac-link {
		padding: 4px 0;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 12.5px;
		cursor: pointer;
	}

	@media (hover: hover) {
		.ac-link:hover {
			color: var(--nv-text);
		}
	}
</style>
