<!-- Just made: it opens the project by itself in three seconds unless the person stays. -->
<script lang="ts">
	import ChatProjectCard from '$lib/ds/thread/ChatProjectCard.svelte';

	let seconds = $state(3);
</script>

<ChatProjectCard name="Pitch deck for the bank" type="presentation" line="presentation · Sora is making it" href="#" opening={seconds > 0 ? { seconds, onstay: () => (seconds = 0) } : undefined} />
