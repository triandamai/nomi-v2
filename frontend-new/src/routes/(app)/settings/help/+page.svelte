<script lang="ts">
	import { onDestroy } from 'svelte';
	import { X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { goto } from '$app/navigation';
	import { docHref, type DocListed } from '$lib/documentation/docs';
	import { invalidate, settingsPage } from '$lib/settings/popup.svelte';
	import { settingsAction } from '$lib/settings/action';
	import { helpDraft } from '$lib/settings/helpDraft.svelte';
	import { HELP_KINDS, HELP_MOST_CHARS, helpKind, helpStatus } from '$lib/settings/help';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { phoneView } from '$lib/phone.svelte';
	import { getThemeContext } from '$lib/themeContext';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Textarea from '$lib/ui/primitives/Textarea.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import SettingsGroup from '$lib/ui/blocks/SettingsGroup.svelte';
	import SettingsScreen from '$lib/ui/blocks/SettingsScreen.svelte';

	let { data } = $props();

	const PATH = '/settings/help';
	const PAUSE_MS = 300;
	const FEWEST_CHARS = 3;
	const language = getLocale();
	const guess = () => data.phone;
	const phone = phoneView(guess());
	const themes = getThemeContext();
	const theme = $derived(themes?.theme ?? data.theme);
	const thread = $derived(data.threads.find((one) => one.id === settingsPage.url.searchParams.get('thread')));
	const when = new Intl.DateTimeFormat(language === 'id' ? 'id-ID' : 'en-GB', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });
	const kinds = HELP_KINDS.map((kind) => ({ value: kind, label: helpKind(kind) }));

	const draft = helpDraft.take();
	let text = $state(draft.text);
	let project = $state.raw(draft.project);
	let kind = $state<string>(draft.text || draft.project ? 'problem' : 'question');
	let busy = $state(false);
	let failed = $state<string>();
	let articles = $state.raw<DocListed[]>([]);
	let timer: ReturnType<typeof setTimeout> | undefined;
	let asked = 0;

	function look(value: string) {
		failed = undefined;
		clearTimeout(timer);
		const mine = ++asked;
		if (thread || value.trim().length < FEWEST_CHARS) return void (articles = []);
		timer = setTimeout(async () => {
			const response = await fetch(`${PATH}/articles?q=${encodeURIComponent(value.trim().slice(0, 200))}`).catch(() => null);
			const found = response?.ok ? ((await response.json()) as DocListed[]) : [];
			if (mine === asked) articles = found;
		}, PAUSE_MS);
	}
	onDestroy(() => clearTimeout(timer));

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		if (busy || !text.trim()) return;
		busy = true;
		const answer = thread ? await settingsAction(PATH, 'reply', { id: thread.id, body: text }) : await settingsAction(PATH, 'ask', { kind, body: text, ...(project && { project: project.id }) });
		busy = false;
		if (!answer.ok) return void (failed = answer.problem?.message ?? m.help_error());
		if (!thread) toasts.show({ kind: 'success', title: m.help_sent() });
		text = '';
		project = null;
		look('');
		await invalidate('app:help');
	}
</script>

<svelte:head><title>{m.account_help()} · {m.app_name()}</title></svelte:head>

{#if thread}
	<SettingsScreen title={helpKind(thread.kind)} phone={phone.current} {theme} nested back={{ href: PATH, label: m.account_help() }}>
		<ol class="hp-talk">
			{#each thread.messages as message (message.id)}
				<li class:hp-team={message.from_team}>
					<p class="hp-who">{message.from_team ? m.help_team() : m.help_you()} · <time datetime={message.created_at}>{when.format(new Date(message.created_at))}</time></p>
					<p class="hp-said">{message.body}</p>
				</li>
			{/each}
		</ol>
		<form class="hp-form" onsubmit={submit}>
			<Textarea label={m.help_reply()} rows={3} maxlength={HELP_MOST_CHARS} bind:value={text} error={failed} oninput={look} />
			<div class="hp-send"><Button variant="primary" type="submit" loading={busy} disabled={!text.trim()}>{m.help_send()}</Button></div>
		</form>
	</SettingsScreen>
{:else}
	<SettingsScreen title={m.account_help()} phone={phone.current} {theme} back={{ href: '/settings', label: m.settings_nav() }}>
		<form class="hp-form" onsubmit={submit}>
			<Textarea label={m.help_box()} placeholder={m.help_box_hint()} rows={4} maxlength={HELP_MOST_CHARS} bind:value={text} error={failed} oninput={look} />
			{#if project}
				<p class="hp-about">
					<span>{m.help_about_project({ project: project.name })}</span>
					<Button variant="ghost" size="sm" iconOnly ariaLabel={m.help_about_project_off()} onclick={() => (project = null)}><Icon icon={X} size={14} /></Button>
				</p>
			{/if}
			{#if articles.length}
				<SettingsGroup title={m.help_maybe()}>
					{#each articles as article (article.slug)}
						<SettingRow title={article.title} hint={article.excerpt} href={docHref(article.slug, language)} />
					{/each}
				</SettingsGroup>
			{/if}
			<div class="hp-send">
				<div class="hp-kind"><Select ariaLabel={m.help_kind()} options={kinds} bind:value={kind} /></div>
				<Button variant="primary" type="submit" loading={busy} disabled={!text.trim()}>{m.help_send()}</Button>
			</div>
		</form>
		{#if data.threads.length}
			<SettingsGroup title={m.help_yours()}>
				{#each data.threads as one (one.id)}
					<SettingRow title={one.messages[0]?.body ?? helpKind(one.kind)} hint="{helpStatus(one.status)} · {when.format(new Date(one.updated_at))}" href="{PATH}?thread={one.id}" />
				{/each}
			</SettingsGroup>
		{/if}
	</SettingsScreen>
{/if}

<style>
	.hp-form {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.hp-about {
		display: flex;
		align-items: center;
		align-self: flex-start;
		gap: 4px;
		max-width: 100%;
		margin: -8px 0 0;
		padding-inline-start: 12px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-md);
		color: var(--nv-text-2);
		font-size: 14px;
		overflow-wrap: anywhere;
	}

	.hp-send {
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
	}

	.hp-kind {
		width: 200px;
		margin-inline-end: auto;
	}

	.hp-talk {
		display: flex;
		flex-direction: column;
		gap: 20px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.hp-who {
		margin: 0 0 4px;
		color: var(--nv-text-3);
		font-size: 13px;
	}

	.hp-said {
		margin: 0;
		line-height: 1.55;
		overflow-wrap: anywhere;
		white-space: pre-wrap;
	}

	.hp-team .hp-said {
		padding: 12px 16px;
		border-radius: var(--nv-r-md);
		background: var(--nv-surface-2);
	}
</style>
