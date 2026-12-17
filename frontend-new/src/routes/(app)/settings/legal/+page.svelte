<script lang="ts">
	import { ArrowRight, ArrowUpRight, Bell, CircleCheck, Download, FileArchive, Inbox, Mail, Plug, RotateCw } from '@lucide/svelte';
	import { enhance } from '$app/forms';
	import { invalidate } from '$app/navigation';
	import { refreshInBackground } from '$lib/navigation/refresh';
	import { m } from '$lib/paraglide/messages';
	import { resolveTimeZone } from '$lib/adapters/time';
	import { phoneView } from '$lib/phone.svelte';
	import { legalIcon } from '$lib/legal/names';
	import Button from '$lib/ds/actions/Button.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import LargeTitle from '$lib/ds/chrome/LargeTitle.svelte';
	import PhoneBackBar from '$lib/ds/chrome/PhoneBackBar.svelte';
	import PageToc from '$lib/ds/settings/PageToc.svelte';
	import RelatedLinks from '$lib/ds/settings/RelatedLinks.svelte';
	import SettingRow from '$lib/ds/settings/SettingRow.svelte';
	import SettingsGroup from '$lib/ds/settings/SettingsGroup.svelte';
	import PhoneSettingsGroup from '$lib/ds/settings/PhoneSettingsGroup.svelte';

	// Settings › Terms & privacy (App / Settings / Legal B3fkH, J8sAi; phone y4fTZ, fqucL): what the
	// person agreed to (version, when, Read), every other document (version, PDF), and their data:
	// news and offers (set in General › Notifications), Email us, and Delete account (in General).
	// Group names are sentence case, as on General (AGENTS.md §9). "Download my data" (UU PDP Art. 13)
	// asks the backend for the export, says it's being made (the page looks again every 15s until it's
	// ready; the inbox says so too), then offers the zip until it runs out. Left out: the tip "Changes
	// save as you go" (nothing on this page saves).
	let { data, form } = $props();
	const guess = () => data.phone;
	const phone = phoneView(guess());

	const timeZone = $derived(resolveTimeZone(data.timeZone, undefined));
	const day = (iso: string) => new Intl.DateTimeFormat(data.lang === 'en' ? 'en-GB' : 'id-ID', { day: 'numeric', month: 'short', year: 'numeric', timeZone }).format(new Date(iso));
	let exportForm: HTMLFormElement | undefined = $state();

	$effect(() => {
		if (data.exportJob.kind !== 'preparing') return;
		const timer = setInterval(() => void refreshInBackground('app:legal'), 15_000);
		return () => clearInterval(timer);
	});
	const megabytes = (bytes: number) => `${(bytes / 1_000_000).toLocaleString(data.lang === 'en' ? 'en-GB' : 'id-ID', { maximumFractionDigits: 1 })} MB`;
	const exportLine = $derived(
		data.exportJob.kind === 'ready'
			? m.legal_settings_export_ready({ size: megabytes(data.exportJob.sizeBytes), date: day(data.exportJob.expiresAt) })
			: data.exportJob.kind === 'preparing'
				? m.legal_settings_export_preparing()
				: data.exportJob.kind === 'failed'
					? m.legal_settings_export_failed()
					: m.legal_settings_export_none(),
	);
	const EXPORT_FILE = '/settings/legal/export';
	const agreedTitle = (document: 'terms' | 'privacy') => (document === 'terms' ? m.legal_doc_ketentuan() : m.legal_doc_privasi());
	const versionLine = (version: string | null, effective: string | null) =>
		!version ? undefined : effective ? m.legal_settings_version_line({ version, date: effective }) : m.legal_settings_version_only({ version });
	const promosLine = $derived(data.promos === null ? m.legal_settings_promos_where() : data.promos ? m.legal_settings_promos_on() : m.legal_settings_promos_off());
	const NOTIFICATIONS = '/settings/general#notifications';

	const groups = $derived([
		{ href: '#agreed', label: m.legal_settings_agreed() },
		{ href: '#documents', label: m.legal_settings_all() },
		{ href: '#data', label: m.legal_settings_data() },
	]);
	let scroller: HTMLElement | undefined = $state();
	let active = $state('#agreed');
	function follow() {
		if (!scroller) return;
		const top = scroller.getBoundingClientRect().top + 96;
		const passed = groups.filter((group) => (document.querySelector(group.href)?.getBoundingClientRect().top ?? Infinity) <= top);
		active = passed.at(-1)?.href ?? groups[0].href;
	}
</script>

<svelte:head><title>{m.settings_legal()} · {m.app_name()}</title></svelte:head>

{#if phone.current}
	<div class="h-full overflow-y-auto">
		<PhoneBackBar label={m.nav_you()} href="/settings" />
		<LargeTitle title={m.settings_legal()} />
		<div class="flex flex-col gap-5 px-4 pt-1 pb-8">
			<PhoneSettingsGroup
				label={m.legal_settings_agreed()}
				rows={data.agreed.map((row) => ({
					key: row.document,
					href: data.hrefs[row.document],
					icon: legalIcon(row.slug),
					label: agreedTitle(row.document),
					meta: row.version ? `v${row.version}${row.current ? ' ✓' : ''}` : undefined,
					mono: true,
				}))}
			/>
			{#if !data.statusLoaded}<p class="-mt-3 px-1 text-phone-sm text-text-3">{m.legal_settings_status_unloaded()}</p>{/if}
			<PhoneSettingsGroup label={m.legal_settings_all()} rows={(data.documents ?? []).map((doc) => ({ key: doc.slug, href: doc.href, icon: legalIcon(doc.slug), label: doc.title }))} />
			{#if !data.documents}<p class="-mt-3 px-1 text-phone-sm text-text-3">{m.legal_unavailable()}</p>{/if}
			<PhoneSettingsGroup
				label={m.legal_settings_data()}
				rows={[
					...(data.exportJob.kind === 'unavailable'
						? []
						: [
								data.exportJob.kind === 'ready'
									? { key: 'export', href: EXPORT_FILE, download: true, icon: FileArchive, label: m.legal_settings_export(), sub: exportLine }
									: data.exportJob.kind === 'preparing'
										? { key: 'export', icon: FileArchive, label: m.legal_settings_export(), sub: exportLine, onclick: () => invalidate('app:legal') }
										: { key: 'export', icon: FileArchive, label: m.legal_settings_export(), sub: exportLine, onclick: () => exportForm?.requestSubmit() },
							]),
					{ key: 'promos', href: NOTIFICATIONS, icon: Bell, label: m.legal_settings_promos(), meta: data.promos === null ? undefined : data.promos ? m.legal_settings_on() : m.legal_settings_off() },
					{ key: 'email', href: 'mailto:legal@nomi.build', icon: Mail, label: m.legal_settings_email_row() },
				]}
			/>
		</div>
	</div>
{:else}
	<div bind:this={scroller} onscroll={follow} class="h-full overflow-y-auto">
		<div class="flex gap-14 px-4 pt-8 pb-10 lg:px-12">
			<div class="flex max-w-220 min-w-0 flex-1 flex-col gap-7">
				<header class="flex flex-col gap-1.5">
					<h1 class="text-display font-medium tracking-display text-text">{m.settings_legal()}</h1>
					<p class="text-body text-text-2">{m.legal_settings_intro()}</p>
				</header>

				<SettingsGroup id="agreed" title={m.legal_settings_agreed()} description={data.statusLoaded ? m.legal_settings_agreed_body() : m.legal_settings_status_unloaded()}>
					{#each data.agreed as row (row.document)}
						<SettingRow title={agreedTitle(row.document)} description={versionLine(row.version, row.effective)}>
							{#snippet control()}
								{#if data.statusLoaded}
									{#if row.current && row.acceptedAt}
										<span class="inline-flex items-center gap-1.5 text-caption text-text-3">
											<span class="inline-flex text-accent"><Icon icon={CircleCheck} size={14} /></span>
											{m.legal_settings_accepted({ date: day(row.acceptedAt) })}
										</span>
									{:else}
										<span class="text-caption text-text-3">{m.legal_settings_not_accepted()}</span>
									{/if}
								{/if}
								<Button label={m.legal_settings_read()} variant="ghost" iconStart={ArrowUpRight} href={data.hrefs[row.document]} external />
							{/snippet}
						</SettingRow>
					{/each}
				</SettingsGroup>

				<SettingsGroup id="documents" title={m.legal_settings_all()} description={data.documents ? m.legal_settings_all_body() : m.legal_unavailable()}>
					{#each data.documents ?? [] as doc (doc.slug)}
						<SettingRow title={doc.title} description={doc.about}>
							{#snippet control()}
								<span class="font-mono text-label text-text-3">v{doc.version}</span>
								<a
									href={doc.pdf}
									download
									aria-label={m.legal_download_pdf_of({ title: doc.title })}
									class="inline-flex h-7.5 items-center gap-2 rounded-sm px-3 text-ui text-text-2 outline-offset-2 hover:bg-surface-2 hover:text-text focus-visible:outline-2 focus-visible:outline-focus"
								>
									<span class="inline-flex text-text-3"><Icon icon={Download} size={14} /></span>
									{m.legal_settings_pdf()}
								</a>
							{/snippet}
						</SettingRow>
					{/each}
				</SettingsGroup>

				<SettingsGroup id="data" title={m.legal_settings_data()} description={m.legal_settings_data_body()}>
					{#if data.exportJob.kind !== 'unavailable'}
						<SettingRow title={m.legal_settings_export()} description={exportLine}>
							{#snippet control()}
								{#if data.exportJob.kind === 'ready'}
									<a
										href={EXPORT_FILE}
										download
										class="inline-flex h-7.5 items-center gap-2 rounded-sm px-3 text-ui text-text-2 outline-offset-2 hover:bg-surface-2 hover:text-text focus-visible:outline-2 focus-visible:outline-focus"
									>
										<span class="inline-flex text-text-3"><Icon icon={Download} size={14} /></span>
										{m.legal_settings_export_download()}
									</a>
								{:else if data.exportJob.kind === 'preparing'}
									<Button label={m.legal_settings_export_preparing_button()} variant="ghost" loading disabled />
								{:else}
									<Button
										label={data.exportJob.kind === 'failed' ? m.legal_settings_export_again() : m.legal_settings_export_request()}
										variant="ghost"
										iconStart={data.exportJob.kind === 'failed' ? RotateCw : FileArchive}
										onclick={() => exportForm?.requestSubmit()}
									/>
								{/if}
							{/snippet}
						</SettingRow>
						{#if form?.action === 'requestExport' && !form.ok}<p role="alert" class="pt-2 text-caption text-danger">{m.legal_settings_export_request_failed()}</p>{/if}
					{/if}
					<SettingRow title={m.legal_settings_promos()} description={promosLine}>
						{#snippet control()}<Button label={m.legal_settings_change()} variant="ghost" iconStart={Bell} href={NOTIFICATIONS} />{/snippet}
					</SettingRow>
					<SettingRow title={m.legal_settings_else()} description={m.legal_settings_else_body()}>
						{#snippet control()}<Button label={m.legal_settings_email()} variant="ghost" iconStart={Mail} href="mailto:legal@nomi.build" />{/snippet}
					</SettingRow>
					<SettingRow title={m.legal_settings_delete()} description={m.legal_settings_delete_body()}>
						{#snippet control()}<Button label={m.legal_settings_go_general()} variant="ghost" iconStart={ArrowRight} href="/settings/general" />{/snippet}
					</SettingRow>
				</SettingsGroup>
			</div>
			<aside class="sticky top-0 hidden w-58 shrink-0 flex-col gap-5 self-start pt-24 xl:flex">
				<PageToc label={m.general_on_page()} links={groups} {active} />
				<RelatedLinks
					label={m.general_related()}
					links={[
						{ href: '/inbox', label: m.nav_inbox(), icon: Inbox },
						{ href: '/settings/connections', label: m.settings_connections(), icon: Plug },
					]}
				/>
			</aside>
		</div>
	</div>
{/if}

<form bind:this={exportForm} method="POST" action="?/requestExport" use:enhance hidden></form>
