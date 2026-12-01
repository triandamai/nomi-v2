<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import LegalHubView from '$lib/legal/LegalHubView.svelte';

	let { data } = $props();
</script>

<svelte:head>
	<title>{m.legal_hub_title({}, { locale: data.lang })} · Nomi</title>
	<meta name="description" content={m.legal_hub_intro({}, { locale: data.lang })} />
</svelte:head>

<LegalHubView lang={data.lang} hrefs={{ id: '/legal', en: '/legal?lang=en' }} documents={data.documents} />
