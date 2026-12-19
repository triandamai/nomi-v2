<script lang="ts">
	import { enhance } from '$app/forms';
	import { onMount } from 'svelte';
	import type { Attachment } from 'svelte/attachments';
	import { secondsUntil } from '$lib/auth/format';
	import type { CodeProblem } from '$lib/auth/problems';
	import { m } from '$lib/paraglide/messages';
	import AuthStep from '$lib/ui/blocks/AuthStep.svelte';
	import OtpInput from '$lib/ui/blocks/OtpInput.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';

	let { data, form } = $props();

	let code = $state('');
	let checking = $state(false);
	let verifyForm = $state<HTMLFormElement>();
	let cancelForm = $state<HTMLFormElement>();
	const loaded = () => data;
	let resendAt = $state(Date.now() + loaded().resendIn * 1000);
	let sendsLeft = $state(loaded().sendsLeft);
	let now = $state(Date.now());
	const resendIn = $derived(secondsUntil(resendAt, now));

	const problem = $derived<CodeProblem | null>(form?.problem ?? null);
	const ended = $derived(data.expired || problem === 'expired' || problem === 'locked');

	$effect(() => {
		if (!form) return;
		if (form.resent && form.resendIn !== undefined && form.sendsLeft !== undefined) {
			resendAt = Date.now() + form.resendIn * 1000;
			sendsLeft = form.sendsLeft;
		} else if (form.problem === 'wait' && form.seconds) {
			resendAt = Date.now() + form.seconds * 1000;
		} else if (form.problem === 'too_many_codes') {
			sendsLeft = 0;
		}
	});

	onMount(() => {
		const timer = setInterval(() => (now = Date.now()), 1000);
		return () => clearInterval(timer);
	});

	const error = $derived.by(() => {
		switch (problem) {
			case 'wrong_code':
				return form?.attemptsLeft === 1 ? m.verify_wrong_last() : m.verify_wrong({ left: String(form?.attemptsLeft ?? 0) });
			case 'incomplete':
				return m.verify_incomplete();
			case 'email_failed':
				return m.verify_email_failed();
			case 'registration_disabled':
				return m.auth_registration_disabled();
			case 'login_disabled':
				return m.auth_login_disabled();
			case 'auth_restricted':
				return m.auth_access_restricted();
			case 'unreachable':
				return m.auth_unreachable();
			case 'failed':
				return m.verify_failed();
			default:
				return undefined;
		}
	});

	const status = $derived.by(() => {
		if (checking) return m.verify_checking();
		if (form?.resent) return m.verify_resent();
		if (problem === 'wait') return m.verify_wait();
		if (problem === 'too_many_codes') return m.verify_too_many_codes();
		return undefined;
	});

	const verifyAttach: Attachment<HTMLFormElement> = (node) =>
		enhance(node, ({ cancel }) => {
			if (checking) return cancel();
			checking = true;
			return async ({ result, update }) => {
				await update({ reset: false });
				checking = false;
				if (result.type === 'failure') code = '';
			};
		}).destroy;
	const resendAttach: Attachment<HTMLFormElement> = (node) => enhance(node, () => async ({ update }) => update({ reset: false })).destroy;
</script>

<AuthStep
	title={m.verify_title()}
	subtitle={data.minutes && !ended ? m.verify_sub({ email: data.email, minutes: String(data.minutes) }) : m.verify_sub_short({ email: data.email })}
	alert={ended
		? {
				title: problem === 'locked' ? m.verify_locked() : m.verify_expired(),
				actionLabel: m.verify_start_over(),
				onAction: () => cancelForm?.requestSubmit(),
			}
		: undefined}
>
	{#if !ended}
		<form class="vf-code" method="POST" action="?/verify" bind:this={verifyForm} {@attach verifyAttach}>
			<OtpInput
				name="code"
				label={m.code_label()}
				digitLabel={(n) => m.code_digit({ n: String(n) })}
				bind:value={code}
				disabled={checking}
				autofocus
				{error}
				oncomplete={() => verifyForm?.requestSubmit()}
			/>
		</form>

		<p class="vf-status" role="status">{status ?? ''}</p>

		{#if data.mailApp}
			<Button
				href={data.mailApp === 'gmail' ? 'https://mail.google.com/mail/u/0/#inbox' : 'https://outlook.live.com/mail/0/'}
				target="_blank"
				variant="secondary"
				size="lg"
				width="full"
			>
				{data.mailApp === 'gmail' ? m.mail_open_gmail() : m.mail_open_outlook()}
			</Button>
		{/if}

		<div class="vf-help">
			<p class="vf-quiet">{m.verify_spam()}</p>
			<div class="vf-actions">
				{#if sendsLeft <= 0}
					<Button type="button" variant="secondary" size="lg" width="full" disabled>{m.verify_no_more()}</Button>
				{:else if resendIn > 0}
					<Button type="button" variant="secondary" size="lg" width="full" disabled>
						<span class="vf-timer" role="timer">{m.verify_resend_wait({ seconds: String(resendIn) })}</span>
					</Button>
				{:else}
					<form method="POST" action="?/resend" {@attach resendAttach}>
						<Button type="submit" variant="secondary" size="lg" width="full">{m.verify_resend()}</Button>
					</form>
				{/if}
				<form method="POST" action="?/cancel" bind:this={cancelForm}>
					<Button type="submit" variant="ghost" size="lg" width="full">{m.verify_change_email()}</Button>
				</form>
			</div>
		</div>
	{:else}
		<form method="POST" action="?/cancel" bind:this={cancelForm} hidden></form>
	{/if}
</AuthStep>

<style>
	.vf-code {
		display: flex;
	}

	.vf-status {
		margin: -8px 0 0;
		color: var(--nv-text-2);
		font-size: 14px;
	}

	.vf-status:empty {
		position: absolute;
		width: 1px;
		height: 1px;
		margin: 0;
		overflow: hidden;
		clip-path: inset(50%);
		white-space: nowrap;
	}

	.vf-help {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.vf-actions {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.vf-timer {
		font-variant-numeric: tabular-nums;
	}

	.vf-quiet {
		margin: 0;
		color: var(--nv-text-3);
		font-size: 13px;
		font-variant-numeric: tabular-nums;
	}
</style>
