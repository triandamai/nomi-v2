<script lang="ts">
	import { untrack, type ComponentProps, type Snippet } from 'svelte';
	import { navigating } from '$app/state';
	import ShellMain from '$lib/ui/shells/ShellMain.svelte';
	import WorkspaceShell from './WorkspaceShell.svelte';
	import { getShellHost } from './shellHost.svelte';

	type Props = Omit<ComponentProps<typeof WorkspaceShell>, 'stage'> & { topbar?: Snippet; children: Snippet };

	let {
		theme,
		personName,
		recents,
		unread,
		usage,
		crew,
		streaming = false,
		onNewChat,
		drawerOpen = $bindable(false),
		searchOpen = $bindable(false),
		topbar,
		children,
	}: Props = $props();

	const host = getShellHost();
	const arriving = untrack(() => Boolean(navigating?.to));

	const shown = {
		get streaming() {
			return streaming;
		},
		get onNewChat() {
			return onNewChat;
		},
		get drawerOpen() {
			return drawerOpen;
		},
		set drawerOpen(open) {
			drawerOpen = open;
		},
		get searchOpen() {
			return searchOpen;
		},
		set searchOpen(open) {
			searchOpen = open;
		},
	};

	$effect.pre(() => untrack(() => host?.attach(shown)));
</script>

{#snippet main()}
	<ShellMain {topbar} {arriving}>{@render children()}</ShellMain>
{/snippet}

{#if host}
	{@render main()}
{:else}
	<WorkspaceShell {theme} {personName} {recents} {unread} {usage} {crew} {streaming} {onNewChat} bind:drawerOpen bind:searchOpen stage={main} />
{/if}
