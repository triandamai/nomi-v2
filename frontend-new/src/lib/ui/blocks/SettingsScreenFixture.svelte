<script lang="ts">
	import SettingRow from './SettingRow.svelte';
	import SettingsGroup from './SettingsGroup.svelte';
	import SettingsScreen from './SettingsScreen.svelte';

	let { phone = false, tabs = false }: { phone?: boolean; tabs?: boolean } = $props();
</script>

<div data-nv-root data-theme="dark">
	<SettingsScreen title="Account" {phone}>
		{#if tabs}<div class="nv-tabs-bar">Members</div>{/if}
		<SettingsGroup title="Sign-in">
			<SettingRow title="Email" hint="budi@nomi.test" />
			<SettingRow title="Password" />
		</SettingsGroup>
		<SettingsGroup><SettingRow title="Quiet hours" /></SettingsGroup>
		<SettingsGroup title="Devices"><SettingRow title="Chrome on macOS" /></SettingsGroup>
	</SettingsScreen>
</div>
