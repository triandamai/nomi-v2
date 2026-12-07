<script lang="ts">
	import Button from '$ds/actions/Button.svelte';
	import Dialog from '$ds/overlays/Dialog.svelte';
	import type { Member, User } from '$lib/domain/types';
	import Person from '$lib/ui/Person.svelte';
	import Pill from '$lib/ui/Pill.svelte';
	import { api } from '$lib/ui/client.svelte';

	type AccountSummary = User & { disabled: boolean };

	let {
		open = $bindable(false),
		members,
		accounts = [],
	}: {
		open?: boolean;
		members: Member[];
		accounts?: AccountSummary[];
	} = $props();

	let busyKey = $state('');

	async function toggleMember(member: Member) {
		busyKey = `m-${member.id}`;
		try {
			await api(
				'PATCH',
				'/api/wiki/access',
				{ memberId: member.id, canEditWiki: !member.canEditWiki },
				`${member.name} ${!member.canEditWiki ? 'can now edit Wiki' : 'set to read-only'}`,
			);
		} finally {
			busyKey = '';
		}
	}

	async function toggleAccount(account: AccountSummary) {
		busyKey = `u-${account.id}`;
		try {
			await api(
				'PATCH',
				'/api/wiki/access',
				{ userId: account.id, canEditWiki: !account.canEditWiki },
				`${account.name} ${!account.canEditWiki ? 'can now edit Wiki' : 'set to read-only'}`,
			);
		} finally {
			busyKey = '';
		}
	}

	const unlinkedAccounts = $derived(accounts.filter((a) => !a.disabled && a.memberId === null));
</script>

<Dialog
	bind:open
	wide
	title="Wiki edit permissions"
	description="All @nomi.build teammates can read the Wiki. Founders and admins can edit by default; grant or revoke editing for specific teammates below."
>
	<div class="flex max-h-96 flex-col gap-3 overflow-y-auto">
		<div class="overflow-hidden rounded-sm border border-border bg-surface">
			{#each members.filter((m) => m.active) as m (m.id)}
				<div class="flex items-center justify-between gap-3 border-t border-border px-3 py-2.5 first:border-t-0">
					<div class="min-w-0">
						<Person name={m.name} />
						<div class="mt-0.5 truncate font-mono text-label text-text-3">{m.email ?? 'Invite pending'}</div>
					</div>
					<div class="flex shrink-0 items-center gap-2">
						<Pill tone={m.isFounder ? 'info' : 'muted'} label={m.isFounder ? 'Founder' : 'Team'} />
						{#if m.isFounder}
							<Pill tone="go" label="Editor" />
						{:else}
							<Button
								variant={m.canEditWiki ? 'secondary' : 'primary'}
								label={m.canEditWiki ? 'Revoke' : 'Grant edit'}
								loading={busyKey === `m-${m.id}`}
								onclick={() => toggleMember(m)}
							/>
						{/if}
					</div>
				</div>
			{/each}
		</div>

		{#if unlinkedAccounts.length}
			<div class="flex flex-col gap-1.5">
				<div class="font-mono text-label tracking-label text-text-3 uppercase">Other accounts</div>
				<div class="overflow-hidden rounded-sm border border-border bg-surface">
					{#each unlinkedAccounts as a (a.id)}
						<div class="flex items-center justify-between gap-3 border-t border-border px-3 py-2.5 first:border-t-0">
							<div class="min-w-0">
								<div class="truncate text-ui font-medium text-text">{a.name}</div>
								<div class="truncate font-mono text-label text-text-3">{a.email}</div>
							</div>
							<div class="flex shrink-0 items-center gap-2">
								{#if a.role === 'admin'}
									<Pill tone="info" label="Admin" />
								{:else}
									<Button
										variant={a.canEditWiki ? 'secondary' : 'primary'}
										label={a.canEditWiki ? 'Revoke' : 'Grant edit'}
										loading={busyKey === `u-${a.id}`}
										onclick={() => toggleAccount(a)}
									/>
								{/if}
							</div>
						</div>
					{/each}
				</div>
			</div>
		{/if}
	</div>

	{#snippet actions()}
		<Button variant="secondary" label="Done" onclick={() => (open = false)} />
	{/snippet}
</Dialog>
