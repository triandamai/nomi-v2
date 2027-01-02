<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { sandboxRow } from '$lib/admin/logs';
	import LogView from '$lib/admin/ui/LogView.svelte';

	let { data } = $props();

	const log = $derived(data.feed.ok ? { rows: data.feed.data.entries.map((entry) => sandboxRow(entry, getLocale())), page: data.feed.data.page, more: data.feed.data.more } : { problem: data.feed.problem });
</script>

<LogView
	title={data.title}
	intro={m.admin_logs_sandbox_intro()}
	back={{ href: '/admin/observability/sandboxes', label: m.admin_page_sandbox_log() }}
	path="/admin/observability/sandboxes/{data.id}"
	scope="project"
	query=""
	problems={data.problems}
	{...log}
/>
