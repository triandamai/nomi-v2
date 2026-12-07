<!-- While it works: under the agent's byline, the row counts the words as they stream; open, the text follows its newest line. -->
<script lang="ts">
	import AgentByline from '$lib/ds/identity/AgentByline.svelte';
	import LiveThinking from '$lib/ds/thread/LiveThinking.svelte';

	const text = 'You asked why October spending feels high. Dana has 142 transactions this month against 118 in September.\n\nFood is the jump: Rp 2,1 jt vs Rp 1,4 jt. Checking the weekday orders before I say it…';
</script>

<div class="flex flex-col gap-2">
	<AgentByline agent="nomi" name="Nomi" meta="deepseek-flash · Working for 8s" />
	<LiveThinking live label="Thinking" count={36} {text} open />
</div>
