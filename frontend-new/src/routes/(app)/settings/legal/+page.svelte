<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import { resolveTimeZone } from '$lib/adapters/time';
	import { phoneView } from '$lib/phone.svelte';
	import { getThemeContext } from '$lib/themeContext';
	import Button from '$lib/ui/primitives/Button.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import SettingsGroup from '$lib/ui/blocks/SettingsGroup.svelte';
	import SettingsScreen from '$lib/ui/blocks/SettingsScreen.svelte';

	let { data } = $props();
	const guess = () => data.phone;
	const phone = phoneView(guess());
	const themes = getThemeContext();
	const theme = $derived(themes?.theme ?? data.theme);

	const timeZone = $derived(resolveTimeZone(data.timeZone, undefined));
	const day = (iso: string) => new Intl.DateTimeFormat(data.lang === 'en' ? 'en-GB' : 'id-ID', { day: 'numeric', month: 'short', year: 'numeric', timeZone }).format(new Date(iso));
	const agreedTitle = (document: 'terms' | 'privacy') => (document === 'terms' ? m.legal_doc_ketentuan() : m.legal_doc_privasi());
	const agreedLine = (row: (typeof data.agreed)[number]) =>
		[
			row.version && m.legal_settings_version_only({ version: row.version }),
			data.statusLoaded && (row.current && row.acceptedAt ? m.legal_settings_accepted({ date: day(row.acceptedAt) }) : m.legal_settings_not_accepted()),
		]
			.filter(Boolean)
			.join(' · ');
</script>

<svelte:head><title>{m.settings_legal()} · {m.app_name()}</title></svelte:head>

<SettingsScreen title={m.settings_legal()} phone={phone.current} {theme} back={{ href: '/settings', label: m.settings_nav() }}>
	<SettingsGroup title={m.legal_settings_agreed()} note={data.statusLoaded ? undefined : m.legal_settings_status_unloaded()}>
		{#each data.agreed as row (row.document)}
			<SettingRow title={agreedTitle(row.document)} hint={agreedLine(row)}>
				{#snippet control()}<Button size="sm" href={data.hrefs[row.document]} target="_blank" ariaLabel="{m.legal_settings_read()}: {agreedTitle(row.document)}">{m.legal_settings_read()}</Button>{/snippet}
			</SettingRow>
		{/each}
	</SettingsGroup>

	{#if data.documents?.length !== 0}
		<SettingsGroup title={m.legal_settings_all()} note={data.documents ? undefined : m.legal_unavailable()}>
			{#each data.documents ?? [] as doc (doc.slug)}
				<SettingRow title={doc.title} hint={doc.about}>
					{#snippet control()}
						<Button size="sm" variant="ghost" href={doc.pdf} ariaLabel={m.legal_download_pdf_of({ title: doc.title })}>{m.legal_settings_pdf()}</Button>
						<Button size="sm" href={doc.href} target="_blank" ariaLabel="{m.legal_settings_read()}: {doc.title}">{m.legal_settings_read()}</Button>
					{/snippet}
				</SettingRow>
			{/each}
		</SettingsGroup>
	{/if}

	<SettingsGroup title={m.legal_settings_data()}>
		<SettingRow title={m.legal_settings_mine()} href="/settings/general" />
		<SettingRow title={m.legal_settings_else()} hint="legal@nomi.build">
			{#snippet control()}<Button size="sm" href="mailto:legal@nomi.build">{m.legal_settings_email()}</Button>{/snippet}
		</SettingRow>
	</SettingsGroup>
</SettingsScreen>
