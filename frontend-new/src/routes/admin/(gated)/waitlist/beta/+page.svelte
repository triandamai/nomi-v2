<script lang="ts">
	import { enhance } from '$app/forms';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { can } from '$lib/admin/access';
	import { dateTime } from '$lib/admin/format';
	import PageHeader from '$lib/ds/admin/PageHeader.svelte';
	import FormSection from '$lib/ds/admin/FormSection.svelte';
	import StatTile from '$lib/ds/admin/StatTile.svelte';
	import Notice from '$lib/ds/admin/Notice.svelte';
	import ConfirmDialog from '$lib/ds/admin/ConfirmDialog.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Status from '$lib/ds/status/Status.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';

	let { data, form } = $props();

	const language = getLocale();
	const number = (value: number) => value.toLocaleString(language === 'en' ? 'en-GB' : 'id-ID');
	const canManage = $derived(can(data.access, 'waitlist', 'manage'));

	let confirming = $state(false);
	let busy = $state(false);
	let setForm: HTMLFormElement | undefined = $state();
</script>

<PageHeader title={m.admin_page_beta()} intro={m.admin_beta_intro()} />

{#if data.beta.ok}
	{@const beta = data.beta.data}
	{@const closing = beta.beta === 'open'}
	<div class="flex flex-col gap-6">
		<div class="grid gap-3 sm:grid-cols-2">
			<StatTile label={m.admin_beta_users()} value={number(beta.beta_users)} note={m.admin_beta_users_note({ count: number(beta.already_on_list) })} />
			<StatTile label={m.admin_beta_staff()} value={number(beta.staff)} note={m.admin_beta_staff_note({ domains: beta.staff_domains.map((domain) => `@${domain}`).join(', ') })} />
		</div>

		{#snippet footer()}
			<Button label={closing ? m.admin_beta_close() : m.admin_beta_open_action()} variant={closing ? 'danger' : 'inverse'} loading={busy} onclick={() => (confirming = true)} />
		{/snippet}
		<FormSection title={m.admin_beta_section()} footer={canManage ? footer : undefined} danger={closing}>
			{#snippet aside()}
				<Status kind={closing ? 'live' : 'attention'} label={closing ? m.admin_beta_open() : m.admin_beta_closed()} />
			{/snippet}
			<p class="font-mono text-label text-text-3">{m.admin_beta_changed({ when: dateTime(beta.changed_at, language) })}</p>
			{#if form?.action === 'set' && form.ok}
				<Notice kind="success" text={form.data.beta === 'closed' ? m.admin_beta_closed_done({ count: number(form.data.moved_to_waitlist) }) : m.admin_beta_opened_done()} />
			{:else if form?.action === 'set' && !form.ok}
				<Notice kind="error" text={m.admin_waitlist_action_failed()} detail={form.problem?.message || undefined} />
			{/if}
		</FormSection>

		<form
			bind:this={setForm}
			method="POST"
			action="?/set"
			hidden
			use:enhance={() => {
				busy = true;
				return async ({ update }) => {
					await update({ reset: false });
					busy = false;
				};
			}}
		>
			<input type="hidden" name="beta" value={closing ? 'closed' : 'open'} />
		</form>

		<ConfirmDialog
			bind:open={confirming}
			title={closing ? m.admin_beta_close_title() : m.admin_beta_open_title()}
			body={closing ? m.admin_beta_close_body({ count: number(beta.beta_users) }) : m.admin_beta_open_body()}
			confirmLabel={closing ? m.admin_beta_close() : m.admin_beta_open_action()}
			cancelLabel={m.admin_cancel()}
			{busy}
			onconfirm={() => {
				confirming = false;
				setForm?.requestSubmit();
			}}
		/>
	</div>
{:else}
	<LoadFailed title={m.admin_beta_failed()} problem={data.beta.problem} />
{/if}
