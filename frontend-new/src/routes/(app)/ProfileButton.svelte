<script lang="ts">
	import { page } from '$app/state';
	import { getAccountContext } from '$lib/accountContext';
	import ProfileMenu from '$lib/ui/blocks/ProfileMenu.svelte';

	type Props = {
		name: string;
		initials: string;
		active?: boolean;
		dark: boolean;
		onTheme: (theme: 'light' | 'dark') => void;
	};

	let props: Props = $props();

	const account = getAccountContext();
	const shell = $derived(page.data as { person?: { email?: string | null }; workspaces?: { id: string; name: string; chosen?: boolean }[] } | undefined);
</script>

<ProfileMenu {...props} email={shell?.person?.email ?? undefined} workspaces={shell?.workspaces} onWorkspace={account?.chooseWorkspace} onSignOut={account?.signOut} />
