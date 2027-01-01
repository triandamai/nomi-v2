<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { turnRow } from '$lib/admin/logs';
	import LogView from '$lib/admin/ui/LogView.svelte';

	let { data } = $props();

	const log = $derived(data.feed.ok ? { rows: data.feed.data.entries.map((entry) => turnRow(entry, getLocale())), page: data.feed.data.page, more: data.feed.data.more } : { problem: data.feed.problem });
</script>

<LogView title={m.admin_page_turn_log()} intro={m.admin_logs_turns_intro()} path="/admin/observability/turns" query={data.query} problems={data.problems} {...log} />
