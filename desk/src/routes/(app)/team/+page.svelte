<script lang="ts">
	import { enhance } from '$app/forms';
	import { Copy } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import TextField from '$ds/inputs/TextField.svelte';
	import PageHeader from '$lib/ui/PageHeader.svelte';
	import Person from '$lib/ui/Person.svelte';
	import Pill from '$lib/ui/Pill.svelte';
	import Section from '$lib/ui/Section.svelte';
	import Select from '$lib/ui/Select.svelte';
	import { toast } from '$lib/ui/client.svelte';
	import { timeAgo } from '$lib/ui/ws';

	let { data, form } = $props();
	const ws = $derived(data.ws);
	let memberId = $state('');
	let role = $state('member');
	const unlinked = $derived(ws.members.filter((m) => !m.hasAccount && m.active));

	async function copy(text: string) {
		try {
			await navigator.clipboard.writeText(text);
			toast('Invite link copied');
		} catch {
			toast('Select the link and copy it');
		}
	}
</script>

<PageHeader title="Team" sub="Who’s on the desk. Sign-in is limited to @{data.domain} addresses." />

<div class="flex flex-col gap-10">
	<Section title="Members" sub="Owners of posts and the @nomibuild rotation">
		<div class="overflow-x-auto rounded-md border border-border bg-surface">
			<table class="w-full min-w-140 text-ui">
				<thead><tr class="text-left font-mono text-label tracking-label text-text-3 uppercase"><th class="px-3 py-2 font-normal">Name</th><th class="px-3 py-2 font-normal">Sign-in</th><th class="px-3 py-2 font-normal">Role</th><th class="px-3 py-2 font-normal">Wiki</th>{#if data.admin || data.canManageWiki}<th class="px-3 py-2 font-normal"></th>{/if}</tr></thead>
				<tbody>
					{#each ws.members as m (m.id)}
						<tr class={['border-t border-border', !m.active && 'opacity-60']}>
							<td class="px-3 py-2.5"><Person name={m.name} /></td>
							<td class="px-3 py-2.5 text-caption">{#if m.hasAccount}<span class="text-text-2">{m.email}</span>{:else}<span class="text-text-3">No account yet</span>{/if}</td>
							<td class="px-3 py-2.5"><Pill tone={m.isFounder ? 'info' : 'muted'} label={m.isFounder ? 'Founder' : 'Content team'} /></td>
							<td class="px-3 py-2.5"><Pill tone={m.canEditWiki ? 'go' : 'muted'} label={m.canEditWiki ? 'Can edit' : 'Read only'} /></td>
							{#if data.admin || data.canManageWiki}
								<td class="px-3 py-2.5 text-right whitespace-nowrap">
									{#if data.canManageWiki}
										<form method="POST" action="?/toggle" use:enhance class="inline">
											<input type="hidden" name="id" value={m.id} /><input type="hidden" name="wiki" value={String(!m.canEditWiki)} />
											<button class="text-caption text-text-3 hover:text-text">{m.canEditWiki ? 'Revoke wiki edit' : 'Grant wiki edit'}</button>
										</form>
									{/if}
									{#if data.admin}
										<form method="POST" action="?/toggle" use:enhance class="ml-3 inline">
											<input type="hidden" name="id" value={m.id} /><input type="hidden" name="founder" value={String(!m.isFounder)} />
											<button class="text-caption text-text-3 hover:text-text">{m.isFounder ? 'Not a founder' : 'Make founder'}</button>
										</form>
										<form method="POST" action="?/toggle" use:enhance class="ml-3 inline">
											<input type="hidden" name="id" value={m.id} /><input type="hidden" name="active" value={String(!m.active)} />
											<button class="text-caption text-text-3 hover:text-text">{m.active ? 'Deactivate' : 'Reactivate'}</button>
										</form>
									{/if}
								</td>
							{/if}
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
		{#if data.admin}
			<form method="POST" action="?/member" use:enhance class="flex flex-wrap items-end gap-3">
				<div class="w-56"><TextField label="Add a member" name="name" placeholder="Name" error={form?.memberError} /></div>
				<label class="flex h-8.5 items-center gap-2 text-ui text-text-2"><input type="checkbox" name="founder" class="accent-[var(--nm-accent)]" />Founder</label>
				<Button type="submit" variant="secondary" label="Add" />
			</form>
		{/if}
	</Section>

	{#if data.admin}
		<Section title="Invite someone" sub="They get a one-time link, valid 7 days, to set their password">
			<form method="POST" action="?/invite" use:enhance class="grid gap-3 rounded-md border border-border bg-surface p-4 md:grid-cols-[minmax(0,1.4fr)_minmax(0,1fr)_minmax(0,0.8fr)_auto] md:items-end">
				<TextField label="Work email" name="email" type="email" placeholder="name@{data.domain}" error={form?.inviteError} value={form?.email ?? ''} />
				<Select label="Team member" name="memberId" bind:value={memberId} options={[{ value: '', label: 'Not on the roster' }, ...unlinked.map((m) => ({ value: String(m.id), label: m.name }))]} />
				<Select label="Role" name="role" bind:value={role} options={[{ value: 'member', label: 'Member' }, { value: 'admin', label: 'Admin' }]} />
				<Button type="submit" label="Create link" />
			</form>
			{#if form?.inviteLink}
				<div class="flex flex-wrap items-center gap-2 rounded-md border border-accent bg-accent-bg p-3">
					<span class="text-caption text-text">Send this to {form.invitedEmail}. It works once.</span>
					<code class="min-w-0 flex-1 truncate rounded-xs bg-surface px-2 py-1 font-mono text-caption select-all">{form.inviteLink}</code>
					<Button variant="secondary" label="Copy" iconStart={Copy} onclick={() => copy(form!.inviteLink!)} />
				</div>
			{/if}
			{#if data.invites.length}
				<div class="overflow-hidden rounded-md border border-border bg-surface">
					{#each data.invites as i (i.id)}
						<div class="flex items-center gap-3 border-t border-border px-3 py-2 text-ui first:border-t-0">
							<span class="min-w-0 flex-1 truncate">{i.email}</span><span class="text-caption text-text-3">expires {new Date(i.expiresAt).toLocaleDateString('en-GB', { day: 'numeric', month: 'short' })}</span>
							<form method="POST" action="?/revoke" use:enhance><input type="hidden" name="id" value={i.id} /><button class="text-caption text-text-3 hover:text-danger">Revoke</button></form>
						</div>
					{/each}
				</div>
			{/if}
		</Section>

		<Section title="Accounts">
			{#if form?.accountError}<p class="text-caption text-danger">{form.accountError}</p>{/if}
			<div class="overflow-hidden rounded-md border border-border bg-surface">
				{#each data.accounts as a (a.id)}
					<div class={['flex items-center gap-3 border-t border-border px-3 py-2.5 text-ui first:border-t-0', a.disabled && 'opacity-60']}>
						<Person name={a.name} hideName />
						<span class="flex min-w-0 flex-1 flex-col"><span class="truncate">{a.name} <span class="text-text-3">· {a.email}</span></span><span class="text-caption text-text-3">{a.mustReset ? 'Signs in next with the default password' : a.lastLoginAt ? `Last signed in ${timeAgo(a.lastLoginAt)}` : 'Never signed in'}</span></span>
						<Pill tone={a.role === 'admin' ? 'info' : 'muted'} label={a.role} />
						{#if a.id !== data.user.id && data.canReset && !a.mustReset && !a.disabled}
							<form method="POST" action="?/reset" use:enhance={({ cancel }) => { if (!confirm(`Reset ${a.name}'s password? They'll sign in next with the default password and choose a new one.`)) cancel(); }}><input type="hidden" name="id" value={a.id} /><button class="text-caption text-text-3 hover:text-text">Reset password</button></form>
						{/if}
						{#if a.id !== data.user.id}
							<form method="POST" action="?/disable" use:enhance><input type="hidden" name="id" value={a.id} /><input type="hidden" name="disabled" value={String(!a.disabled)} /><button class="text-caption text-text-3 hover:text-text">{a.disabled ? 'Turn on' : 'Turn off'}</button></form>
						{/if}
					</div>
				{/each}
			</div>
		</Section>
	{:else}
		<p class="text-caption text-text-3">Ask an admin to invite new teammates.</p>
	{/if}
</div>
