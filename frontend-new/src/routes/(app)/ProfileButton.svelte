<script lang="ts">
	import { page } from '$app/state';
	import { getAccountContext } from '$lib/accountContext';
	import { getThemeContext } from '$lib/themeContext';
	import type { Theme } from '$lib/theme';
	import ProfileMenu from '$lib/ui/blocks/ProfileMenu.svelte';

	type Props = {
		name: string;
		initials: string;
		active?: boolean;
		onTheme: (theme: Theme) => void;
	};

	let props: Props = $props();

	const account = getAccountContext();
	const themes = getThemeContext();
	const shell = $derived(page.data as { person?: { email?: string | null }; community?: string | null; theme?: Theme; usage?: { card: { plan: string; used: number } } | null } | undefined);
	const plan = $derived(shell?.usage ? { name: shell.usage.card.plan, used: Math.round(shell.usage.card.used * 100) } : null);
</script>

<ProfileMenu {...props} theme={themes?.theme ?? shell?.theme ?? 'system'} {plan} email={shell?.person?.email ?? undefined} community={shell?.community} onSignOut={account?.signOut} />
