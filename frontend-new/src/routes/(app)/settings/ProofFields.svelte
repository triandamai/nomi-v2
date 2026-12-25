<script lang="ts" module>
	export type ProofState = { with: 'password' | 'code'; password: string; sent: import('$lib/settings/action').Sent | null; code: string };
	export const newProof = (hasPassword: boolean): ProofState => ({ with: hasPassword ? 'password' : 'code', password: '', sent: null, code: '' });
	export const proofFields = (proof: ProofState): Record<string, string> =>
		proof.with === 'password' ? { password: proof.password } : { challenge_id: proof.sent?.challengeId ?? '', code: proof.code };
	export const proofReady = (proof: ProofState) => (proof.with === 'password' ? proof.password.length > 0 : proof.code.length === 6);
</script>

<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import { maskEmail } from '$lib/settings/general';
	import { settingsAction, type Problem, type Sent } from '$lib/settings/action';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import OtpInput from '$lib/ui/blocks/OtpInput.svelte';

	type Props = { proof: ProofState; problem?: Problem; action: 'confirmCode' | 'deleteCode'; email: string; hasPassword: boolean; disabled?: boolean };
	let { proof = $bindable(), problem = $bindable(), action, email, hasPassword, disabled = false }: Props = $props();
	let sending = $state(false);

	async function send() {
		sending = true;
		const answer = await settingsAction('/settings/general', action);
		sending = false;
		problem = answer.ok ? undefined : answer.problem;
		if (answer.ok) proof = { ...proof, code: '', sent: answer.data.code as Sent };
	}

	function swap(way: 'password' | 'code') {
		problem = undefined;
		proof = { ...newProof(true), with: way };
	}
</script>

{#if proof.with === 'password'}
	<input type="email" name="username" autocomplete="username" value={email} hidden readonly />
	<Input label={m.general_password_current()} type="password" name="password" autocomplete="current-password" bind:value={proof.password} error={problem?.field === 'password' ? problem.message : undefined} required {disabled} />
	<button type="button" class="pf-link" onclick={() => swap('code')}>{m.general_delete_use_code()}</button>
{:else}
	{#if proof.sent}
		<p class="pf-say">{m.general_delete_code_sent({ email: proof.sent.email, minutes: proof.sent.minutes })}</p>
		<OtpInput label={m.code_label()} digitLabel={(n) => m.code_digit({ n: String(n) })} bind:value={proof.code} error={problem?.field === 'code' ? problem.message : undefined} disabled={disabled || !!problem?.ended} />
	{:else}
		<p class="pf-say">{m.account_code_hint({ email: maskEmail(email) })}</p>
	{/if}
	<div class="pf-row">
		{#if !proof.sent || problem?.ended}<Button size="sm" loading={sending} onclick={send}>{m.general_email_send()}</Button>{/if}
		{#if hasPassword}<button type="button" class="pf-link" onclick={() => swap('password')}>{m.general_delete_use_password()}</button>{/if}
	</div>
{/if}

<style>
	.pf-say {
		margin: 0;
		font-size: 13px;
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.pf-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 12px;
	}

	.pf-row:empty {
		display: none;
	}

	.pf-link {
		align-self: flex-start;
		min-height: 28px;
		padding: 0;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		font: inherit;
		font-size: 13px;
		text-decoration: underline;
		text-underline-offset: 3px;
		cursor: pointer;
	}
</style>
