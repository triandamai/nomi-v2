<script lang="ts">
	import { onMount } from 'svelte';
	import { ArrowRight, Check, Copy, Download, Eye, FileText, Flag, Link2Off, Lock, LockKeyhole, LogIn } from '@lucide/svelte';
	import { browser } from '$app/environment';
	import { page } from '$app/state';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { crewIdOf } from '$lib/adapters/chat';
	import { clock } from '$lib/chat/dates';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { phoneView } from '$lib/phone.svelte';
	import { legalHref } from '$lib/legal/links';
	import '$lib/ui/tokens.css';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import PublicShell from '$lib/ui/shells/PublicShell.svelte';
	import type { SharedMessageFile } from './+page.server';

	type ReportReason = 'spam' | 'abuse' | 'personal_info' | 'illegal' | 'other';

	const REPORT_REASONS: { value: ReportReason; label: string }[] = [
		{ value: 'spam', label: 'Spam or misleading' },
		{ value: 'abuse', label: 'Harassment or abuse' },
		{ value: 'personal_info', label: 'Personal or private info' },
		{ value: 'illegal', label: 'Illegal content' },
		{ value: 'other', label: 'Something else' },
	];

	let { data } = $props();
	const phoneGuess = () => Boolean((data as { phone?: boolean }).phone);
	const phone = phoneView(phoneGuess());

	const language = getLocale();
	let timeZone = $state<string | undefined>();
	let theme = $state<'dark' | 'light'>('light');
	let copied = $state(false);
	let copyTimer: ReturnType<typeof setTimeout> | null = null;
	let revoked = $state(false);
	let revoking = $state(false);
	let revokeError = $state<string | null>(null);
	let stopConfirmOpen = $state(false);

	let reportOpen = $state(false);
	let reportReason = $state<ReportReason>('spam');
	let reportNote = $state('');
	let reportState = $state<'idle' | 'sending' | 'sent' | 'error'>('idle');
	let reportError = $state<string | null>(null);

	onMount(() => {
		timeZone = Intl.DateTimeFormat().resolvedOptions().timeZone;
		if (browser) {
			theme =
				document.documentElement.dataset.theme === 'dark' ||
				window.matchMedia('(prefers-color-scheme: dark)').matches
					? 'dark'
					: 'light';
		}
	});

	const signIn = $derived(`/sign-in?redirect_to=${encodeURIComponent(page.url.pathname)}`);
	const daysLeft = (iso: string) => Math.max(1, Math.ceil((Date.parse(iso) - Date.now()) / 86_400_000));
	const effectiveState = $derived(revoked ? 'gone' : data.state);

	function viewsLabel(views: number): string {
		if (views <= 0) return 'No views yet';
		return views === 1 ? '1 view' : `${views} views`;
	}

	function fileMetaLabel(file: SharedMessageFile): string {
		const parts = [file.type];
		if (file.pages && file.pages > 0) parts.push(file.pages === 1 ? '1 page' : `${file.pages} pages`);
		else if (file.sizeLabel) parts.push(file.sizeLabel);
		return parts.join(' · ');
	}

	async function copyPageLink() {
		if (!browser) return;
		try {
			await navigator.clipboard?.writeText(page.url.href);
			copied = true;
			if (copyTimer) clearTimeout(copyTimer);
			copyTimer = setTimeout(() => {
				copied = false;
				copyTimer = null;
			}, 1800);
		} catch {
			copied = false;
		}
	}

	async function stopSharing() {
		if (data.state !== 'open' || !data.chat.owner || revoking) return;
		revoking = true;
		revokeError = null;
		try {
			const response = await fetch(`/shared/${encodeURIComponent(data.token)}/revoke`, {
				method: 'DELETE',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({
					session_id: data.chat.owner.sessionId,
					share_id: data.chat.owner.shareId,
				}),
			});
			if (response.ok || response.status === 404) {
				stopConfirmOpen = false;
				revoked = true;
			} else {
				revokeError = "Couldn't turn off this link right now. Try again.";
			}
		} catch {
			revokeError = "Couldn't reach Nomi. Check your connection and try again.";
		} finally {
			revoking = false;
		}
	}

	function openReport() {
		reportReason = 'spam';
		reportNote = '';
		reportState = 'idle';
		reportError = null;
		reportOpen = true;
	}

	async function submitReport() {
		if (data.state !== 'open' || reportState === 'sending') return;
		reportState = 'sending';
		reportError = null;
		try {
			const response = await fetch(`/shared/${encodeURIComponent(data.token)}/report`, {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ reason: reportReason, note: reportNote.trim() || undefined }),
			});
			if (response.ok) {
				reportState = 'sent';
				return;
			}
			const payload = (await response.json().catch(() => null)) as { error?: string } | null;
			if (payload?.error === 'rate_limited') {
				reportError = 'You have sent several reports recently. Please try again later.';
			} else if (payload?.error === 'sign_in') {
				reportError = 'Sign in to report this shared page.';
			} else if (payload?.error === 'gone') {
				reportError = 'This link is no longer available.';
			} else {
				reportError = "Couldn't send your report right now. Please try again.";
			}
			reportState = 'error';
		} catch {
			reportError = "Couldn't reach Nomi. Check your connection and try again.";
			reportState = 'error';
		}
	}
</script>

<svelte:head>
	<title>{effectiveState === 'open' && data.state === 'open' ? (data.chat.title ?? m.shared_untitled()) : m.shared_gone_title()} · {m.app_name()}</title>
	<meta name="robots" content="noindex" />
</svelte:head>

<div class="sh-theme h-dvh overflow-y-auto" style="height: var(--viewport-height, 100dvh)" data-nv-root data-theme={theme}>
	<PublicShell homeHref="/" homeLabel="Nomi" navLabel="Shared chat navigation" nav={[]}>
		{#snippet trailing()}
			<div class="sh-head-actions">
				<Button variant="ghost" size="sm" href={signIn}>
					<Icon icon={LogIn} size={14} />
					<span>{m.shared_sign_in()}</span>
				</Button>
				<Button variant="primary" size="sm" href={data.waitlistActive ? '/waitlist' : '/register'}>
					<span>{data.waitlistActive ? m.waitlist_form_submit() : m.shared_try()}</span>
					<Icon icon={ArrowRight} size={14} />
				</Button>
			</div>
		{/snippet}

		<div class="sh-main">
			{#if effectiveState === 'open' && data.state === 'open'}
				{@const chat = data.chat}
				<div class="sh-thread">
					{#if chat.owner}
						<section class="sh-owner-bar" aria-label="Your shared link">
							<div class="sh-owner-info">
								<span class="sh-owner-label">Shared by you</span>
								<span class="sh-owner-views">
									<Icon icon={Eye} size={13} />
									<span>{viewsLabel(chat.owner.views)}</span>
								</span>
							</div>
							<div class="sh-owner-actions">
								<Button variant="secondary" size="sm" onclick={() => void copyPageLink()}>
									<Icon icon={copied ? Check : Copy} size={13} />
									<span>{copied ? m.copy_done() : m.share_copy()}</span>
								</Button>
								<Button variant="ghost" size="sm" onclick={() => (revokeError = null, (stopConfirmOpen = true))}>
									<Icon icon={Link2Off} size={13} />
									<span>Stop sharing</span>
								</Button>
							</div>
						</section>
					{/if}

					<div class="sh-meta-bar">
						<Badge tone="neutral">{m.shared_read_only()}</Badge>
						{#if chat.title}
							<h1 class="sh-chat-title">{chat.title}</h1>
						{/if}
						<span class="sh-meta-detail">
							{[
								chat.expiresAt ? m.shared_expires({ days: String(daysLeft(chat.expiresAt)) }) : m.shared_no_expiry(),
								chat.masked ? m.shared_masked() : '',
								chat.files ? (chat.filesOpen ? 'files included' : m.files_meta_private()) : '',
							]
								.filter(Boolean)
								.join(' · ')}
						</span>
					</div>

					{#each chat.messages as message, index (index)}
						{@const asked =
							message.sender === 'assistant' && chat.messages[index - 1]?.sender === 'user'
								? chat.messages[index - 1]
								: null}
						{#if message.sender === 'user'}
							<div class="sh-user">
								{#if message.files?.length}
									<ul class="sh-files" aria-label={m.files_sent_files()}>
										{#each message.files as file, fidx (`${file.name}-${fidx}`)}
											{#if chat.filesOpen && file.href}
												<li>
													<a class="sh-file-chip sh-file-link" href="{file.href}?download" target="_blank" rel="noopener noreferrer">
														<span class="sh-file-ic" aria-hidden="true">
															<Icon icon={FileText} size={14} />
														</span>
														<span class="sh-file-copy">
															<span class="sh-file-name">{file.name}</span>
															<span class="sh-file-meta">
																<Icon icon={Download} size={12} />
																<span>{fileMetaLabel(file)}</span>
															</span>
														</span>
													</a>
												</li>
											{:else}
												<li class="sh-file-chip">
													<span class="sh-file-ic" aria-hidden="true">
														<Icon icon={FileText} size={14} />
													</span>
													<span class="sh-file-copy">
														<span class="sh-file-name">{file.name}</span>
														<span class="sh-file-meta">
															<Icon icon={Lock} size={12} />
															<span>{m.files_private({ type: file.type })}</span>
														</span>
													</span>
												</li>
											{/if}
										{/each}
									</ul>
								{/if}
								{#if message.html.trim()}
									<div class="sh-bubble">
										<div class="sh-prose sh-prose-bubble">{@html message.html}</div>
									</div>
								{/if}
							</div>
						{:else}
							<article class="sh-reply" aria-label={message.by ?? 'Nomi'}>
								<div class="sh-byline">
									<Mascot agent={crewIdOf(message.by)} size={20} live />
									<span class="sh-speaker">{message.by ?? 'Nomi'}</span>
									<span class="sh-clock">{clock(message.at, timeZone)}</span>
								</div>
								<div class="sh-prose">{@html message.html}</div>
								{#if message.files?.length}
									<ul class="sh-files sh-files-start" aria-label="Files from the crew">
										{#each message.files as file, fidx (`${file.name}-${fidx}`)}
											{#if chat.filesOpen && file.href}
												<li>
													<a class="sh-file-chip sh-file-link" href="{file.href}?download" target="_blank" rel="noopener noreferrer">
														<span class="sh-file-ic" aria-hidden="true">
															<Icon icon={FileText} size={14} />
														</span>
														<span class="sh-file-copy">
															<span class="sh-file-name">{file.name}</span>
															<span class="sh-file-meta">
																<Icon icon={Download} size={12} />
																<span>{fileMetaLabel(file)}</span>
															</span>
														</span>
													</a>
												</li>
											{:else}
												<li class="sh-file-chip">
													<span class="sh-file-ic" aria-hidden="true">
														<Icon icon={FileText} size={14} />
													</span>
													<span class="sh-file-copy">
														<span class="sh-file-name">{file.name}</span>
														<span class="sh-file-meta">
															<Icon icon={Lock} size={12} />
															<span>{m.files_private({ type: file.type })}</span>
														</span>
													</span>
												</li>
											{/if}
										{/each}
									</ul>
								{/if}
								{#if !chat.filesOpen && (asked?.files?.length || message.files?.length) && chat.sharedBy}
									<p class="sh-lock-note">
										<span class="sh-lock-ic" aria-hidden="true"><Icon icon={Lock} size={13} /></span>
										<span>
											{phone.current
												? m.files_shared_note_phone({ name: chat.sharedBy })
												: m.files_shared_note({ name: chat.sharedBy })}
										</span>
									</p>
								{/if}
							</article>
						{/if}
					{/each}
				</div>
			{:else}
				<div class="sh-state">
					<span class="sh-state-icon" aria-hidden="true">
						<Icon icon={effectiveState === 'signin' ? LockKeyhole : Link2Off} size={20} />
					</span>
					<h1 class="sh-state-title">
						{effectiveState === 'signin' ? m.shared_signin_title() : m.shared_gone_title()}
					</h1>
					<p class="sh-state-body">
						{effectiveState === 'signin' ? m.shared_signin_body() : m.shared_gone_body()}
					</p>
					<div class="sh-state-actions">
						{#if effectiveState === 'signin'}
							<Button variant="secondary" size="md" href={signIn}>
								<Icon icon={LogIn} size={14} />
								<span>{m.shared_sign_in()}</span>
							</Button>
						{/if}
						<Button variant="primary" size="md" href={data.waitlistActive ? '/waitlist' : '/register'}>
							<span>{data.waitlistActive ? m.waitlist_form_submit() : m.shared_try()}</span>
							<Icon icon={ArrowRight} size={14} />
						</Button>
					</div>
				</div>
			{/if}
		</div>

		{#snippet footer()}
			<div class="sh-foot-row">
				<span class="sh-foot-note">{m.shared_made_with()}</span>
				<nav aria-label={m.landing_footer_legal_title()} class="sh-legal">
					{#if effectiveState === 'open' && data.state === 'open'}
						<button type="button" class="sh-foot-btn" onclick={openReport}>
							<Icon icon={Flag} size={12} />
							<span>Report this page</span>
						</button>
					{/if}
					<a href={legalHref('privasi', language === 'en' ? 'en' : 'id')}>{m.landing_footer_privacy()}</a>
					<a href={legalHref('ketentuan', language === 'en' ? 'en' : 'id')}>{m.landing_footer_terms()}</a>
				</nav>
			</div>
		{/snippet}
	</PublicShell>

	<Dialog bind:open={stopConfirmOpen} title="Stop sharing this link?" size="sm">
		<p class="sh-dialog-copy">
			Anyone with this link will immediately lose access. You can always create a new link later from the chat.
		</p>
		{#if revokeError}
			<p class="sh-dialog-err" role="alert">{revokeError}</p>
		{/if}
		{#snippet footer()}
			<Button variant="secondary" onclick={() => (stopConfirmOpen = false)} disabled={revoking}>
				{m.action_cancel()}
			</Button>
			<Button variant="danger" onclick={() => void stopSharing()} disabled={revoking}>
				{revoking ? 'Stopping…' : 'Stop sharing'}
			</Button>
		{/snippet}
	</Dialog>

	<Dialog bind:open={reportOpen} title="Report this shared page" size="sm">
		{#if reportState === 'sent'}
			<div class="sh-report-done" role="status">
				<span class="sh-report-check" aria-hidden="true"><Icon icon={Check} size={16} /></span>
				<p class="sh-dialog-copy">Thanks for letting us know. Our team will review this link.</p>
			</div>
		{:else}
			<div class="sh-report-body">
				<p class="sh-dialog-copy">Tell us what is wrong with this page so our team can review it.</p>
				<div class="sh-reason-list" role="radiogroup" aria-label="Reason for report">
					{#each REPORT_REASONS as item (item.value)}
						<button
							type="button"
							role="radio"
							aria-checked={reportReason === item.value}
							class="sh-reason-chip"
							data-active={reportReason === item.value ? 'true' : undefined}
							onclick={() => (reportReason = item.value)}
						>
							{item.label}
						</button>
					{/each}
				</div>
				<textarea
					bind:value={reportNote}
					rows="3"
					maxlength="1000"
					aria-label="Additional details (optional)"
					placeholder="Add optional details…"
					class="sh-report-note outline-none"
				></textarea>
				{#if reportError}
					<p class="sh-dialog-err" role="alert">{reportError}</p>
				{/if}
			</div>
		{/if}
		{#snippet footer()}
			{#if reportState === 'sent'}
				<Button variant="primary" onclick={() => (reportOpen = false)}>Done</Button>
			{:else}
				<Button variant="secondary" onclick={() => (reportOpen = false)} disabled={reportState === 'sending'}>
					{m.action_cancel()}
				</Button>
				<Button variant="primary" onclick={() => void submitReport()} disabled={reportState === 'sending'}>
					{reportState === 'sending' ? 'Sending…' : 'Send report'}
				</Button>
			{/if}
		{/snippet}
	</Dialog>
</div>

<style>
	.sh-theme {
		min-height: 100svh;
		background: var(--nv-bg);
		color: var(--nv-text);
	}

	.sh-head-actions {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.sh-main {
		display: flex;
		flex: 1;
		flex-direction: column;
		align-items: center;
		padding: 28px var(--ps-gutter, 20px) 56px;
	}

	.sh-thread {
		display: flex;
		width: 100%;
		max-width: 680px;
		flex-direction: column;
		gap: 26px;
	}

	.sh-owner-bar {
		container-type: inline-size;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px 14px;
		padding: 12px 14px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.sh-owner-info {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px 12px;
	}

	.sh-owner-label {
		font-size: 13px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.sh-owner-views {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		font-size: 12px;
		font-family: var(--nv-font-mono);
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.sh-owner-actions {
		display: flex;
		align-items: center;
		gap: 6px;
	}

	.sh-meta-bar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px 10px;
		padding-bottom: 16px;
		border-bottom: 1px solid var(--nv-border);
	}

	.sh-chat-title {
		margin: 0;
		font-size: var(--nv-text-body);
		font-weight: 600;
		color: var(--nv-text);
	}

	.sh-meta-detail {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.sh-user {
		display: flex;
		flex-direction: column;
		align-items: flex-end;
		gap: 8px;
	}

	.sh-files {
		margin: 0;
		padding: 0;
		list-style: none;
		display: flex;
		flex-wrap: wrap;
		justify-content: flex-end;
		gap: 8px;
		max-width: 100%;
	}

	.sh-files-start {
		justify-content: flex-start;
	}

	.sh-file-chip {
		display: inline-flex;
		align-items: center;
		gap: 9px;
		max-width: min(280px, 100%);
		padding: 8px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		text-decoration: none;
		color: inherit;
	}

	.sh-file-link {
		transition: border-color var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.sh-file-link:hover {
			border-color: var(--nv-border-strong);
			background: var(--nv-surface-2);
		}
	}

	.sh-file-ic {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		flex-shrink: 0;
		border-radius: var(--nv-r-sm);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
	}

	.sh-file-copy {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 2px;
	}

	.sh-file-name {
		font-size: 13px;
		font-weight: 500;
		color: var(--nv-text);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.sh-file-meta {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		font-family: var(--nv-font-mono);
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.sh-bubble {
		max-width: min(84%, 560px);
		padding: 11px 15px;
		border-radius: 16px 16px 4px 16px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.sh-reply {
		display: flex;
		flex-direction: column;
		gap: 10px;
		min-width: 0;
	}

	.sh-byline {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.sh-speaker {
		font-size: 13.5px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.sh-clock {
		margin-inline-start: auto;
		font-size: 11.5px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.sh-prose {
		min-width: 0;
		font-size: 15px;
		line-height: 1.65;
		color: var(--nv-text);
		overflow-wrap: anywhere;
	}

	.sh-prose-bubble {
		font-size: 14.5px;
		line-height: 1.5;
	}

	.sh-prose :global(p) {
		margin: 0 0 10px;
	}

	.sh-prose :global(p:last-child) {
		margin-bottom: 0;
	}

	.sh-prose :global(ul),
	.sh-prose :global(ol) {
		margin: 0 0 12px;
		padding-inline-start: 20px;
	}

	.sh-prose :global(li) {
		margin: 4px 0;
	}

	.sh-prose :global(a) {
		color: var(--nv-accent-text);
		text-decoration: underline;
		text-underline-offset: 2px;
	}

	.sh-prose :global(code) {
		padding: 1px 5px;
		border-radius: 5px;
		background: var(--nv-surface-2);
		font-family: var(--nv-font-mono);
		font-size: 0.88em;
	}

	.sh-prose :global(pre) {
		margin: 10px 0;
		padding: 12px 14px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		overflow-x: auto;
		font-family: var(--nv-font-mono);
		font-size: 13px;
		line-height: 1.5;
	}

	.sh-prose :global(pre code) {
		padding: 0;
		background: transparent;
	}

	.sh-prose :global(table) {
		display: block;
		max-width: 100%;
		overflow-x: auto;
		border-collapse: collapse;
		margin: 10px 0;
		font-size: 13.5px;
	}

	.sh-prose :global(th),
	.sh-prose :global(td) {
		padding: 7px 10px;
		border-bottom: 1px solid var(--nv-border);
		text-align: left;
	}

	.sh-prose :global(blockquote) {
		margin: 10px 0;
		padding: 2px 0 2px 12px;
		border-inline-start: 2px solid var(--nv-border-strong);
		color: var(--nv-text-2);
	}

	.sh-lock-note {
		margin: 2px 0 0;
		display: inline-flex;
		align-items: center;
		gap: 7px;
		font-size: 12.5px;
		color: var(--nv-text-3);
	}

	.sh-lock-ic {
		display: inline-flex;
		flex-shrink: 0;
	}

	.sh-state {
		container-type: inline-size;
		display: flex;
		width: 100%;
		max-width: 440px;
		margin-top: 32px;
		flex-direction: column;
		align-items: flex-start;
		gap: 12px;
		padding: 24px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.sh-state-icon {
		display: inline-flex;
		width: 40px;
		height: 40px;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
		color: var(--nv-text-2);
	}

	.sh-state-title {
		margin: 0;
		font-size: var(--nv-text-title);
		font-weight: 600;
		color: var(--nv-text);
	}

	.sh-state-body {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.sh-state-actions {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
		padding-top: 6px;
		width: 100%;
	}

	.sh-foot-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px 16px;
	}

	.sh-foot-note {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.sh-legal {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 16px;
		font-size: var(--nv-text-meta);
	}

	.sh-legal a,
	.sh-foot-btn {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		padding: 0;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		font: inherit;
		text-decoration: none;
		cursor: pointer;
	}

	@media (hover: hover) and (pointer: fine) {
		.sh-legal a:hover,
		.sh-foot-btn:hover {
			color: var(--nv-text);
		}
	}

	.sh-dialog-copy {
		margin: 0;
		font-size: 13.5px;
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.sh-dialog-err {
		margin: 10px 0 0;
		font-size: 12.5px;
		line-height: 1.45;
		color: var(--nv-danger);
	}

	.sh-report-body {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.sh-reason-list {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}

	.sh-reason-chip {
		min-height: 34px;
		padding: 0 12px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border-strong);
		background: transparent;
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	.sh-reason-chip[data-active='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.sh-report-note {
		width: 100%;
		min-height: 76px;
		padding: 9px 11px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-bg);
		color: var(--nv-text);
		font-family: inherit;
		font-size: 13px;
		line-height: 1.45;
		resize: vertical;
	}

	.sh-report-note:focus {
		border-color: var(--nv-accent);
	}

	.sh-report-done {
		display: flex;
		align-items: flex-start;
		gap: 10px;
	}

	.sh-report-check {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 26px;
		height: 26px;
		flex-shrink: 0;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	@container (max-width: 440px) {
		.sh-owner-actions {
			width: 100%;
			display: grid;
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.sh-owner-actions :global(.nv-btn) {
			width: 100%;
			min-height: 40px;
		}

		.sh-state-actions {
			display: grid;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
		}

		.sh-state-actions :global(.nv-btn) {
			width: 100%;
			min-height: 44px;
		}
	}
</style>
