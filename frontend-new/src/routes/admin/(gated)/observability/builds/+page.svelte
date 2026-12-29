<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { buildRow } from '$lib/admin/logs';
	import LogView from '$lib/admin/ui/LogView.svelte';

	let { data } = $props();

	const log = $derived(data.feed.ok ? { rows: data.feed.data.entries.map((entry) => buildRow(entry, getLocale())), page: data.feed.data.page, more: data.feed.data.more } : { problem: data.feed.problem });
</script>

<LogView title={m.admin_page_build_log()} intro={m.admin_logs_builds_intro()} path="/admin/observability/builds" query={data.query} problems={data.problems} {...log} />
