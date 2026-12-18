<script lang="ts">
	import { onMount, type Snippet } from 'svelte';
	import { fromAction } from 'svelte/attachments';
	import { TriangleAlert } from '@lucide/svelte';
	import { applyAction, enhance } from '$app/forms';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { m } from '$lib/paraglide/messages';
	import WaitlistForm, { type WaitlistFormCopy, type WaitlistStatus } from '$lib/ui/blocks/WaitlistForm.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import { campaignFrom, referrerHost, trackHere } from '$lib/waitlist/track';
	import type { JoinProblem } from '$lib/waitlist/join';
	import TurnstileWidget from './TurnstileWidget.svelte';

	type Props = {
		variant?: 'full' | 'inline';
		align?: 'start' | 'center';
		labelHidden?: boolean;
		open: boolean;
		closedMessage?: string;
		email?: string;
		refCode?: string;
		building?: string;
		problem?: JoinProblem | null;
		turnstileSiteKey?: string;
		theme?: 'light' | 'dark';
		meta?: Snippet;
	};

	let {
		variant = 'full',
		align = 'start',
		labelHidden = false,
		open,
		closedMessage = '',
		email = '',
		refCode = '',
		building = $bindable(''),
		problem = null,
		turnstileSiteKey = '',
		theme = 'light',
		meta,
	}: Props = $props();

	let localProblem = $state<JoinProblem | null>(null);
	let submitting = $state(false);
	let offline = $state(false);
	let businessType = $state('');
	let hidden = $state<Record<string, string>>({});
	let emailValue = $state('');
	let turnstileToken = $state('');
	let turnstileReset = $state(0);
	let captchaOpen = $state(false);
	let captchaError = $state(false);
	let pendingForm: HTMLFormElement | null = null;

	const EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

	$effect.pre(() => {
		emailValue = email;
		localProblem = problem;
	});

	onMount(() => {
		hidden = { ...campaignFrom(new URLSearchParams(location.search)), referrer_host: referrerHost(document.referrer, location.hostname) };
	});

	const shown = $derived(localProblem);
	const status: WaitlistStatus = $derived(
		!open || shown === 'closed'
			? 'closed'
			: submitting
				? 'submitting'
				: offline
					? 'offline'
					: shown === 'failed' || shown === 'rate_limited' || shown === 'captcha_failed'
						? 'error'
						: 'idle',
	);
	const emailError = $derived(
		shown === 'email_invalid'
			? m.waitlist_email_invalid()
			: shown === 'email_disposable'
				? m.waitlist_email_disposable()
				: shown === 'email_domain_invalid'
					? m.waitlist_email_domain_invalid()
					: undefined,
	);

	const copy: WaitlistFormCopy = $derived({
		emailLabel: m.waitlist_form_email(),
		emailPlaceholder: m.waitlist_form_email_placeholder(),
		moreLabel: m.waitlist_more(),
		typeLabel: m.waitlist_form_type(),
		types: [
			{ value: '', label: m.waitlist_type_pick() },
			{ value: 'umkm', label: m.waitlist_type_umkm() },
			{ value: 'small_business', label: m.waitlist_type_small_business() },
			{ value: 'company', label: m.waitlist_type_company() },
			{ value: 'freelancer', label: m.waitlist_type_freelancer() },
			{ value: 'other', label: m.waitlist_type_other() },
		],
		buildingLabel: m.waitlist_form_building(),
		buildingPlaceholder: m.waitlist_form_building_placeholder(),
		submit: m.waitlist_form_submit(),
		submitting: m.waitlist_form_submitting(),
		note: m.waitlist_form_note(),
		doneTitle: m.waitlist_form_done_title(),
		doneDetail: m.waitlist_form_done_detail(),
		closedTitle: m.waitlist_form_closed_title(),
		closedDetail: closedMessage || m.waitlist_form_closed_detail(),
		errorDetail:
			shown === 'rate_limited'
				? m.waitlist_form_rate_limited()
				: shown === 'captcha_failed'
					? m.waitlist_form_captcha_failed()
					: m.waitlist_form_error(),
		offlineDetail: m.waitlist_form_offline(),
	});

	function closeCaptcha() {
		captchaOpen = false;
		captchaError = false;
		pendingForm = null;
		turnstileToken = '';
	}

	function retryCaptcha() {
		captchaError = false;
		turnstileToken = '';
		turnstileReset += 1;
	}

	function handleCaptchaVerified(token: string) {
		turnstileToken = token;
		captchaError = false;
		captchaOpen = false;
		const target = pendingForm;
		pendingForm = null;
		if (target) target.requestSubmit();
	}

	function handleCaptchaError() {
		captchaError = true;
		turnstileToken = '';
	}

	const submit: Parameters<typeof enhance>[1] = ({ formElement, formData, cancel }) => {
		if (!navigator.onLine) {
			offline = true;
			cancel();
			return;
		}
		offline = false;
		const trimmedEmail = String(formData.get('email') ?? '').trim();
		if (!EMAIL_RE.test(trimmedEmail)) {
			localProblem = 'email_invalid';
			cancel();
			return;
		}
		if (turnstileSiteKey && !turnstileToken) {
			localProblem = null;
			pendingForm = formElement;
			captchaError = false;
			captchaOpen = true;
			cancel();
			return;
		}
		if (turnstileSiteKey) {
			formData.set('turnstile_token', turnstileToken);
		}
		localProblem = null;
		submitting = true;
		return async ({ result }) => {
			turnstileToken = '';
			if (result.type === 'redirect') {
				trackHere('submit');
				await applyAction(result);
				submitting = false;
				return;
			}
			submitting = false;
			localProblem = result.type === 'failure' ? ((result.data?.problem as JoinProblem | undefined) ?? 'failed') : 'failed';
			if (turnstileSiteKey) turnstileReset += 1;
			trackHere('submit_error');
		};
	};

	const formHidden = $derived({
		...hidden,
		...(refCode ? { ref_code: refCode } : {}),
		...(turnstileSiteKey ? { turnstile_token: turnstileToken } : {}),
	});
	const attach = fromAction(enhance, () => submit);
</script>

<WaitlistForm {variant} {align} {labelHidden} {status} {copy} {emailError} hidden={formHidden} {attach} {meta} action="/waitlist?/join" bind:email={emailValue} bind:businessType bind:building />

{#if turnstileSiteKey}
	<Dialog
		bind:open={captchaOpen}
		size="sm"
		title={m.waitlist_captcha_dialog_title()}
		subtitle={m.waitlist_captcha_dialog_subtitle()}
		onclose={closeCaptcha}
	>
		<div class="jf-captcha-body">
			<TurnstileWidget
				siteKey={turnstileSiteKey}
				{theme}
				bind:token={turnstileToken}
				resetKey={turnstileReset}
				onVerify={handleCaptchaVerified}
				onError={handleCaptchaError}
			/>
			{#if captchaError}
				<div class="jf-captcha-error" role="alert">
					<Icon icon={TriangleAlert} size={14} />
					<span>{m.waitlist_form_captcha_failed()}</span>
				</div>
			{/if}
		</div>
		{#snippet footer()}
			<Button variant="ghost" type="button" onclick={closeCaptcha}>
				<span>{m.waitlist_captcha_dialog_cancel()}</span>
			</Button>
			{#if captchaError}
				<Button variant="primary" type="button" onclick={retryCaptcha}>
					<span>{m.waitlist_captcha_dialog_retry()}</span>
				</Button>
			{/if}
		{/snippet}
	</Dialog>
{/if}

<style>
	.jf-captcha-body {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 12px;
		padding-block: 6px;
	}

	.jf-captcha-error {
		display: flex;
		width: 100%;
		align-items: center;
		gap: 8px;
		padding: 10px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid color-mix(in oklab, var(--nv-danger) 30%, transparent);
		background: var(--nv-danger-soft);
		color: var(--nv-danger);
		font-size: 13px;
		line-height: 1.45;
	}
</style>
