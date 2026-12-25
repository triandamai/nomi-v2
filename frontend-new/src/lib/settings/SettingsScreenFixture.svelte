<script lang="ts">
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import SettingsGroup from '$lib/ui/blocks/SettingsGroup.svelte';
	import SettingsScreen from '$lib/ui/blocks/SettingsScreen.svelte';
	import Tabs from '$lib/ui/primitives/Tabs.svelte';

	let { phone = false, tabs = false }: { phone?: boolean; tabs?: boolean } = $props();
</script>

<div data-nv-root data-theme="dark">
	<SettingsScreen title="Account" {phone}>
		{#if tabs}<Tabs options={[{ value: 'members', label: 'Members' }]} value="members" ariaLabel="Workspace" />{/if}
		<SettingsGroup title="Sign-in">
			<SettingRow title="Email" hint="budi@nomi.test" />
			<SettingRow title="Password" />
		</SettingsGroup>
		<SettingsGroup><SettingRow title="Quiet hours" /></SettingsGroup>
		<SettingsGroup title="Devices"><SettingRow title="Chrome on macOS" /></SettingsGroup>
	</SettingsScreen>
</div>
