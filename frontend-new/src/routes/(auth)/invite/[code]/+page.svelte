<script lang="ts">
	import { enhance } from '$app/forms';
	import type { Attachment } from 'svelte/attachments';
	import { withRedirect } from '$lib/auth/redirects';
	import { m } from '$lib/paraglide/messages';
	import AuthStep from '$lib/ui/blocks/AuthStep.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';

	let { data, form } = $props();
	let busy = $state(false);

	const back = $derived(`/invite/${data.code}`);
	const invite = $derived(data.invite);
	const shown = $derived(form?.problem && form.problem !== 'failed' ? form.problem : invite?.state);

	const ROLES = { owner: m.role_owner, admin: m.role_admin, member: m.role_member };
	const ACCESS = { build: m.invite_access_build, prompt: m.invite_access_prompt, view: m.invite_access_view };

	const attach: Attachment<HTMLFormElement> = (node) =>
		enhance(node, ({ cancel }) => {
			if (busy) return cancel();
			busy = true;
			return async ({ update }) => {
				await update();
				busy = false;
			};
		}).destroy;
</script>

{#snippet home(variant: 'primary' | 'secondary')}
	<Button href="/" {variant} size="lg" width="full">{m.invite_go_home()}</Button>
{/snippet}

{#if !data.signedIn}
	<AuthStep title={m.invite_signed_out_title()} subtitle={data.waitlistActive ? m.invite_signed_out_sub_beta() : m.invite_signed_out_sub()}>
		<div class="iv-actions">
			{#if !data.waitlistActive}
				<Button href={withRedirect('/register', back)} variant="primary" size="lg" width="full">{m.invite_create()}</Button>
			{/if}
			<Button href={withRedirect('/sign-in', back)} variant={data.waitlistActive ? 'primary' : 'secondary'} size="lg" width="full">{m.invite_sign_in()}</Button>
		</div>
	</AuthStep>
{:else if data.missing}
	<AuthStep title={m.invite_missing_title()} subtitle={m.invite_missing_sub()}>
		{@render home('secondary')}
	</AuthStep>
{:else if data.failed || !invite}
	<AuthStep title={m.invite_page_title()} alert={{ title: m.invite_load_failed() }}>
		{@render home('secondary')}
	</AuthStep>
{:else if shown === 'open'}
	<AuthStep
		title={invite.project ? m.invite_project_title({ project: invite.project.name }) : m.invite_open_title({ org: invite.org_name })}
		subtitle={invite.project
			? m.invite_project_sub({ inviter: invite.inviter, project: invite.project.name, org: invite.org_name, access: ACCESS[invite.project.role]() })
			: m.invite_open_sub({ inviter: invite.inviter, org: invite.org_name, role: ROLES[invite.role]() })}
		alert={form?.problem === 'failed' ? { title: m.invite_failed() } : undefined}
	>
		<form class="iv-actions" method="POST" action="?/accept" {@attach attach}>
			{#if invite.project}<input type="hidden" name="project" value={invite.project.id} />{/if}
			<Button type="submit" variant="primary" size="lg" width="full" loading={busy}>
				{invite.project ? m.invite_accept_project({ project: invite.project.name }) : m.invite_accept({ org: invite.org_name })}
			</Button>
			<Button href="/" variant="secondary" size="lg" width="full">{m.invite_not_now()}</Button>
		</form>
	</AuthStep>
{:else if shown === 'member'}
	<AuthStep title={m.invite_member_title({ org: invite.org_name })} subtitle={m.invite_member_sub()}>
		{#if invite.project}
			<Button href="/projects/{invite.project.id}" variant="primary" size="lg" width="full">{m.invite_open_project({ project: invite.project.name })}</Button>
		{:else}
			{@render home('primary')}
		{/if}
	</AuthStep>
{:else if shown === 'expired'}
	<AuthStep title={m.invite_expired_title()} subtitle={m.invite_expired_sub({ inviter: invite.inviter })}>
		{@render home('secondary')}
	</AuthStep>
{:else if shown === 'used'}
	<AuthStep title={m.invite_used_title()} subtitle={m.invite_used_sub({ inviter: invite.inviter })}>
		{@render home('secondary')}
	</AuthStep>
{:else}
	<AuthStep title={m.invite_failed_join_title({ org: invite.org_name })} subtitle={m.invite_failed_other_account({ email: invite.email ?? '' })}>
		<form class="iv-actions" method="POST" action="/sign-out?redirect_to={encodeURIComponent('/invite/' + data.code)}">
			<Button type="submit" variant="primary" size="lg" width="full">{m.invite_switch_account()}</Button>
			{@render home('secondary')}
		</form>
	</AuthStep>
{/if}

<style>
	.iv-actions {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}
</style>
