<script lang="ts">
	import AuthCard from '$lib/ui/blocks/AuthCard.svelte';
	import OtpInput from '$lib/ui/blocks/OtpInput.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import type { NomiRedesignStore } from '../store.svelte';

	type Props = { store: NomiRedesignStore };
	let { store }: Props = $props();

	let step = $state<'auth' | 'otp'>('auth');
	let email = $state('budi@warungkopi.id');
	let otp = $state('');
</script>

<div class="auth-page" data-nv-scroll>
	{#if step === 'auth'}
		<AuthCard
			bind:email
			onGoogle={() => {
				store.toast('Signed in with Google', 'Welcome back, Budi');
				store.openHome();
			}}
			onsubmit={({ mode }) => {
				if (mode === 'reset') {
					step = 'otp';
				} else {
					store.toast('Signed in', email);
					store.openHome();
				}
			}}
		/>
	{:else}
		<div class="otp-card">
			<h2>Enter 6-digit code</h2>
			<p>Sent to {email}</p>
			<OtpInput
				bind:value={otp}
				oncomplete={() => {
					store.toast('Verified', 'You are signed in');
					store.openHome();
				}}
			/>
			<div class="otp-actions">
				<Button variant="ghost" size="sm" onclick={() => (step = 'auth')}>
					<span>Back</span>
				</Button>
				<Button variant="primary" size="sm" onclick={() => store.openHome()}>
					<span>Verify</span>
				</Button>
			</div>
		</div>
	{/if}
</div>

<style>
	.auth-page {
		display: flex;
		min-height: 0;
		flex: 1;
		align-items: center;
		justify-content: center;
		padding: 24px 16px;
		overflow-y: auto;
	}

	.otp-card {
		display: flex;
		width: 100%;
		max-width: 380px;
		flex-direction: column;
		align-items: center;
		gap: 14px;
		padding: 24px 20px;
		border-radius: 16px;
		background: var(--nv-surface);
		box-shadow: var(--nv-panel-shadow);
		text-align: center;
	}

	.otp-card h2 {
		margin: 0;
		font-size: 18px;
		font-weight: 600;
	}

	.otp-card p {
		margin: 0;
		font-size: 13px;
		color: var(--nv-text-2);
	}

	.otp-actions {
		display: flex;
		gap: 8px;
		padding-top: 6px;
	}
</style>
