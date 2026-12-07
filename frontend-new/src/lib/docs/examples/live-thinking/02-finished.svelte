<!-- Once the answer lands: folded, with how long it thought and how many words. -->
<script lang="ts">
	import AgentByline from '$lib/ds/identity/AgentByline.svelte';
	import LiveThinking from '$lib/ds/thread/LiveThinking.svelte';

	const text = 'You asked why October spending feels high. Dana has 142 transactions this month against 118 in September.\n\nFood is the jump: Rp 2,1 jt vs Rp 1,4 jt. Most of the difference is GoFood after 21:00 on weekdays, not groceries.';
</script>

<div class="flex flex-col gap-2">
	<AgentByline agent="nomi" name="Nomi" meta="15:37 · 20s" />
	<LiveThinking label="Thought for 20s" count={40} {text} />
</div>
