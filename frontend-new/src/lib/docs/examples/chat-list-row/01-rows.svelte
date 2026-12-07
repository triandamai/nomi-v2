<!-- Rows: one the crew is working in, one in a project, and one from earlier. -->
<script lang="ts">
	import ChatListRow from '$lib/ds/thread/ChatListRow.svelte';

	const menu = [{ label: 'Pin to top' }, { label: 'Rename', shortcut: 'F2' }, { label: 'Move to a project' }, 'divider' as const, { label: 'Delete chat', danger: true }];
</script>

<div class="flex w-full max-w-220 flex-col">
	<ChatListRow href="#deck" title="Pitch deck Es Kopi Cekek" time="now" agent="sora" working="Sora is working · 00:42" project={{ name: 'Es Kopi Cekek', kind: 'presentation', href: '#es-kopi' }} more="More for Pitch deck Es Kopi Cekek" {menu} />
	<ChatListRow href="#menu" title="Menu app Warung Bu Sri" line="Koda: Added the order page and the WhatsApp button." time="11:20" agent="koda" project={{ name: 'warung-bu-sri', kind: 'web', href: '#warung' }} more="More for Menu app Warung Bu Sri" {menu} />
	<ChatListRow href="#bca" title="Mutasi BCA September" line="Maya: Rp 4.820.000 out, most of it on 3 transfers." time="Mon 19 Oct" agent="maya" more="More for Mutasi BCA September" {menu} />
</div>
