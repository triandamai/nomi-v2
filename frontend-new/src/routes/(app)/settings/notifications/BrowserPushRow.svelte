<script lang="ts">
	import { onMount } from 'svelte';
	import { m } from '$lib/paraglide/messages';
	import { browserPush, startBrowserPush, stopBrowserPush, type PushState } from '$lib/settings/browserPush';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';

	let push = $state<PushState>('unavailable');
	let busy = $state(false);
	const HINTS: Record<PushState, () => string | undefined> = {
		unavailable: () => undefined,
		off: m.notif_browser_body,
		on: m.notif_browser_on,
		blocked: m.notif_browser_blocked,
	};

	onMount(async () => (push = await browserPush()));

	async function change() {
		busy = true;
		try {
			if (push === 'on') {
				await stopBrowserPush();
				push = 'off';
			} else push = await startBrowserPush();
		} catch {
			toasts.show({ kind: 'error', title: m.notif_browser_failed() });
		}
		busy = false;
	}
</script>

{#if push !== 'unavailable'}
	<SettingRow title={m.notif_browser()} hint={HINTS[push]()}>
		{#snippet control()}
			{#if push !== 'blocked'}<Button size="sm" loading={busy} onclick={change}>{push === 'on' ? m.notif_browser_stop() : m.notif_browser_start()}</Button>{/if}
		{/snippet}
	</SettingRow>
{/if}
