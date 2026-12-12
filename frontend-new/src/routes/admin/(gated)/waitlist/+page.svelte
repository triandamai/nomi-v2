<script lang="ts">
	import { enhance } from '$app/forms';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { can } from '$lib/admin/access';
	import { dateTime } from '$lib/admin/format';
	import { countOf, RANGES, type Count } from '$lib/admin/waitlist';
	import PageHeader from '$lib/ds/admin/PageHeader.svelte';
	import FormSection from '$lib/ds/admin/FormSection.svelte';
	import StatTile from '$lib/ds/admin/StatTile.svelte';
	import UsageChart, { type ChartBar } from '$lib/ds/admin/UsageChart.svelte';
	import TextArea from '$lib/ds/admin/TextArea.svelte';
	import Notice from '$lib/ds/admin/Notice.svelte';
	import TextField from '$lib/ds/inputs/TextField.svelte';
	import Toggle from '$lib/ds/inputs/Toggle.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Status from '$lib/ds/status/Status.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';

	let { data, form } = $props();

	const language = getLocale();
	const number = (value: number) => value.toLocaleString(language === 'en' ? 'en-GB' : 'id-ID');
	const canManage = $derived(can(data.access, 'waitlist', 'manage'));
	const initiallyOpen = () => (data.summary.ok ? data.summary.data.settings.status === 'open' : true);
	let open = $state(initiallyOpen());

	const dayLabel = (date: string) => new Intl.DateTimeFormat(language === 'en' ? 'en-GB' : 'id-ID', { day: 'numeric', month: 'short', timeZone: 'UTC' }).format(new Date(`${date}T00:00:00Z`));

	function roundUp(value: number): number {
		if (value <= 5) return 5;
		const step = 10 ** Math.floor(Math.log10(value));
		return Math.ceil(value / step) * step;
	}

	const typeLabels: Record<string, () => string> = {
		umkm: m.waitlist_type_umkm,
		small_business: m.waitlist_type_small_business,
		company: m.waitlist_type_company,
		freelancer: m.waitlist_type_freelancer,
		other: m.waitlist_type_other,
	};
	const sourceLabels: Record<string, () => string> = { form: m.admin_waitlist_source_form, beta: m.admin_waitlist_source_beta };
	const localeLabels: Record<string, string> = { id: 'Bahasa Indonesia', en: 'English' };
</script>

{#snippet breakdown(title: string, counts: Count[], label: (key: string) => string)}
	<section class="flex min-w-0 flex-col gap-2 rounded-md bg-bg p-4 outline -outline-offset-1 outline-border">
		<h3 class="text-caption text-text-2">{title}</h3>
		{#if counts.length === 0}
			<p class="text-caption text-text-3">{m.admin_waitlist_none()}</p>
		{:else}
			<ul class="flex flex-col">
				{#each counts as each (each.key)}
					<li class="flex items-center justify-between gap-3 border-b border-border py-1.5 last:border-b-0">
						<span class="min-w-0 truncate text-ui text-text">{label(each.key)}</span>
						<span class="font-mono text-ui text-text tabular-nums">{number(each.count)}</span>
					</li>
				{/each}
			</ul>
		{/if}
	</section>
{/snippet}

<PageHeader title={m.admin_page_waitlist()} intro={m.admin_waitlist_intro()} />

<nav class="mb-4 flex flex-wrap gap-2" aria-label={m.admin_waitlist_range()}>
	{#each RANGES as range (range)}
		<a
			href={`?days=${range}`}
			aria-current={data.days === range ? 'page' : undefined}
			class={['rounded-full px-3 py-1.5 text-caption outline -outline-offset-1 outline-border hover:text-text', data.days === range ? 'bg-surface-2 text-text' : 'text-text-2']}
		>
			{m.admin_waitlist_range_days({ days: String(range) })}
		</a>
	{/each}
</nav>

{#if data.summary.ok}
	{@const s = data.summary.data}
	{@const max = roundUp(Math.max(0, ...s.days.map((day) => day.submits)))}
	{@const bars: ChartBar[] = s.days.map((day, index) => ({
		key: day.date,
		value: day.submits,
		tick: index % 7 === 0 || (index === s.days.length - 1 && index % 7 >= 4) ? dayLabel(day.date) : undefined,
		tooltip: [dayLabel(day.date), m.admin_waitlist_chart_tip({ submits: number(day.submits), visitors: number(day.visitors) })],
	}))}
	<div class="flex flex-col gap-6">
		<div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
			<StatTile label={m.admin_waitlist_total()} value={number(s.total)} note={m.admin_waitlist_total_note({ beta: number(countOf(s.by_source, 'beta')), form: number(countOf(s.by_source, 'form')) })} />
			<StatTile label={m.admin_waitlist_waiting()} value={number(countOf(s.by_status, 'waiting'))} note={`${m.admin_waitlist_emailed()}: ${number(countOf(s.by_status, 'emailed'))}`} />
			<StatTile label={m.admin_waitlist_joined()} value={number(countOf(s.by_status, 'joined'))} note={`${m.admin_waitlist_unsubscribed()}: ${number(countOf(s.by_status, 'unsubscribed'))}`} />
			<StatTile label={m.admin_waitlist_conversion()} value={`${(s.conversion * 100).toLocaleString(language === 'en' ? 'en-GB' : 'id-ID', { maximumFractionDigits: 1 })}%`} note={`${m.admin_waitlist_submits()} ${number(s.submits)} · ${m.admin_waitlist_visitors()} ${number(s.visitors)}`} />
		</div>

		<UsageChart title={m.admin_waitlist_chart()} {bars} {max} axis={[number(max), number(max / 2), '0']} />

		<div class="grid gap-3 md:grid-cols-2 xl:grid-cols-4">
			{@render breakdown(m.admin_waitlist_by_source(), s.by_source, (key) => sourceLabels[key]?.() ?? key)}
			{@render breakdown(m.admin_waitlist_by_type(), s.by_business_type, (key) => typeLabels[key]?.() ?? key)}
			{@render breakdown(m.admin_waitlist_by_utm(), s.by_utm_source, (key) => key || m.admin_waitlist_direct())}
			{@render breakdown(m.admin_waitlist_by_locale(), s.by_locale, (key) => localeLabels[key] ?? key)}
		</div>

		{#snippet footer()}<Button label={m.admin_save()} variant="inverse" type="submit" />{/snippet}
		<form method="POST" action="?/save" use:enhance={() => ({ update }) => update({ reset: false })}>
			<FormSection title={m.admin_waitlist_settings()} description={m.admin_waitlist_settings_desc()} footer={canManage ? footer : undefined}>
				{#snippet aside()}
					<Status kind={s.settings.status === 'open' ? 'live' : 'attention'} label={s.settings.status === 'open' ? m.admin_waitlist_open() : m.admin_waitlist_closed()} />
				{/snippet}
				<div class="flex flex-col gap-4">
					<Toggle label={m.admin_waitlist_open_switch()} bind:checked={open} disabled={!canManage} />
					<input type="hidden" name="open" value={open ? 'on' : ''} />
					<TextArea label={m.admin_waitlist_closed_message()} name="closed_message" value={s.settings.closed_message} helper={m.admin_waitlist_closed_message_helper()} maxlength={500} disabled={!canManage} />
					<TextField label={m.admin_waitlist_launch_date()} name="launch_date" value={s.settings.launch_date} placeholder="2027-02-07" helper={m.admin_waitlist_launch_date_helper()} mono disabled={!canManage} autocomplete="off" />
					<p class="font-mono text-label text-text-3">{dateTime(s.settings.updated_at, language)}</p>
				</div>
				{#if form?.action === 'save' && form.ok}
					<Notice kind="success" text={m.admin_waitlist_saved()} />
				{:else if form?.action === 'save' && !form.ok}
					<Notice kind="error" text={m.admin_waitlist_save_failed()} detail={form.problem?.message || undefined} />
				{/if}
			</FormSection>
		</form>
	</div>
{:else}
	<LoadFailed title={m.admin_waitlist_failed()} problem={data.summary.problem} />
{/if}
