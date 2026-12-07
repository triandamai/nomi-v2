<script lang="ts">
	import { Download, X } from '@lucide/svelte';
	import { chatUi } from './chat.svelte';
</script>

{#if chatUi.lightbox}
	<div
		role="dialog"
		aria-label="Image preview"
		class="fixed inset-0 z-50 flex flex-col items-center justify-center bg-black/85 p-4 backdrop-blur-xs"
		onclick={() => (chatUi.lightbox = null)}
		onkeydown={(e) => e.key === 'Escape' && (chatUi.lightbox = null)}
		tabindex="-1"
	>
		<div class="mb-3 flex w-full max-w-5xl items-center justify-between text-white" onclick={(e) => e.stopPropagation()} onkeydown={() => {}} role="presentation">
			<span class="truncate text-ui font-medium">{chatUi.lightbox.title}</span>
			<div class="flex items-center gap-2">
				<a
					href={chatUi.lightbox.url}
					download={chatUi.lightbox.title}
					class="inline-flex items-center gap-1.5 rounded-sm bg-white/15 px-2.5 py-1 text-caption text-white hover:bg-white/25"
				>
					<Download size={13} /> Download
				</a>
				<button type="button" onclick={() => (chatUi.lightbox = null)} class="rounded-sm bg-white/15 p-1.5 text-white hover:bg-white/25" aria-label="Close">
					<X size={16} />
				</button>
			</div>
		</div>
		<div onclick={(e) => e.stopPropagation()} onkeydown={() => {}} role="presentation">
			<img
				src={chatUi.lightbox.url}
				alt={chatUi.lightbox.title}
				class="max-h-[82dvh] max-w-[92vw] rounded-md object-contain shadow-float"
			/>
		</div>
	</div>
{/if}
