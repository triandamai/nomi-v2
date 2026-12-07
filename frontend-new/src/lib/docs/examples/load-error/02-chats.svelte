<!-- Chats: the same error with the Chats page's words. -->
<script lang="ts">
	import LoadError from '$lib/ds/projects/LoadError.svelte';
</script>

<LoadError reason="502 from Nomi’s server · 09:14" title="Couldn’t load your chats" body="Your chats are safe; only this list failed." onretry={() => {}} />
