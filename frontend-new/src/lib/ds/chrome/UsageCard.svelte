<script lang="ts">
	import { ArrowUpRight } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '../foundations/Icon.svelte';
	import Meter from '../status/Meter.svelte';

	type Props = { plan: string; used: number; caption: string; href: string };
	let { plan, used, caption, href }: Props = $props();
</script>

<div class="flex flex-col gap-3 rounded-md bg-surface p-3.5 shadow-card">
	<Meter label={plan} value={used} {caption} roomy />
	<a {href} class="inline-flex items-center gap-1.5 self-start rounded-xs text-caption font-medium text-text-2 outline-offset-2 transition-press hover:text-text">
		{m.nav_plan_usage()}
		<Icon icon={ArrowUpRight} size={13} />
	</a>
</div>
