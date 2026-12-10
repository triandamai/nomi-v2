<script lang="ts">
	import { goto } from '$app/navigation';
	import { Hash, Lock, MessageSquare, Sparkles, X } from '@lucide/svelte';
	import { chatUi, dismissChatToast } from './chat.svelte';
</script>

{#if chatUi.chatToast}
	{@const t = chatUi.chatToast}
	<div
		role="status"
		class="fixed right-4 bottom-16 z-50 flex w-[min(360px,calc(100vw-2rem))] items-start gap-2.5 rounded-md border border-border-strong bg-surface p-3 shadow-float md:bottom-5"
	>
		<button
			type="button"
			onclick={() => {
				const href = t.href;
				dismissChatToast();
				goto(href);
			}}
			class="flex min-w-0 flex-1 items-start gap-2.5 text-left"
		>
			<span class="mt-0.5 inline-flex size-7 shrink-0 items-center justify-center rounded-sm bg-accent-bg/40 text-accent">
				{#if t.isBot}
					<Sparkles size={14} />
				{:else if t.channelKind === 'private'}
					<Lock size={13} />
				{:else if t.channelKind === 'public'}
					<Hash size={13} />
				{:else}
					<MessageSquare size={13} />
				{/if}
			</span>
			<span class="min-w-0 flex-1">
				<span class="flex items-center gap-1.5 text-caption font-semibold text-text">
					<span class="truncate">{t.senderName}</span>
					{#if t.channelLabel}
						<span class="truncate font-normal text-text-3">in {t.channelLabel}</span>
					{/if}
				</span>
				<span class="mt-0.5 line-clamp-2 block text-caption text-text-2">{t.snippet}</span>
			</span>
		</button>
		<button
			type="button"
			onclick={dismissChatToast}
			aria-label="Dismiss message alert"
			class="shrink-0 rounded-xs p-0.5 text-text-3 hover:bg-surface-2 hover:text-text"
		>
			<X size={13} />
		</button>
	</div>
{/if}
