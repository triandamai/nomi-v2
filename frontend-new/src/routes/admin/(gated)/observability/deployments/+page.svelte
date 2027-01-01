<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { deploymentRow } from '$lib/admin/logs';
	import LogView from '$lib/admin/ui/LogView.svelte';

	let { data } = $props();

	const log = $derived(data.feed.ok ? { rows: data.feed.data.entries.map((entry) => deploymentRow(entry, getLocale())), page: data.feed.data.page, more: data.feed.data.more } : { problem: data.feed.problem });
</script>

<LogView title={m.admin_page_deployment_log()} intro={m.admin_logs_deployments_intro()} path="/admin/observability/deployments" query={data.query} problems={data.problems} {...log} />
