<script lang="ts">
	import '$lib/ui/tokens.css';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import ShellMain from '$lib/ui/shells/ShellMain.svelte';
	import type { Section } from '$lib/navigation/section';

	type Props = {
		label: string;
		to?: Section | null;
	};

	let { label, to = null }: Props = $props();
	const ROWS = 5;
</script>

{#if to}
	<ShellMain arriving>
		<div class="pl-stage" data-kind={to === 'home' || to === 'chats' ? to : 'page'} role="status" aria-busy="true" aria-live="polite" data-page-loading>
			{#if to === 'home'}
				<div class="pl-home-center" aria-hidden="true">
					<Skeleton shape="circle" width="44px" height="44px" />
					<Skeleton shape="line" width="260px" height="24px" />
					<Skeleton shape="line" width="190px" height="14px" />
					<div class="pl-home-box">
						<Skeleton shape="card" width="100%" height="96px" />
					</div>
					<div class="pl-home-chips">
						<Skeleton shape="card" width="132px" height="32px" />
						<Skeleton shape="card" width="148px" height="32px" />
						<Skeleton shape="card" width="124px" height="32px" />
					</div>
				</div>
			{:else if to === 'chats'}
				<div class="pl-top-center" aria-hidden="true">
					<Skeleton shape="circle" width="32px" height="32px" />
					<Skeleton shape="line" width="64px" height="12px" />
				</div>

				<div class="pl-messages" aria-hidden="true">
					<div class="pl-bubble-right">
						<Skeleton shape="card" width="220px" height="40px" />
					</div>
					<div class="pl-reply-left">
						<div class="pl-reply-head">
							<Skeleton shape="circle" width="20px" height="20px" />
							<Skeleton shape="line" width="88px" height="12px" />
						</div>
						<Skeleton shape="line" width="76%" height="14px" />
						<Skeleton shape="line" width="54%" height="14px" />
					</div>
				</div>

				<div class="pl-composer-dock" aria-hidden="true">
					<Skeleton shape="card" width="100%" height="52px" />
				</div>

			{:else}
				<div class="pl-page" aria-hidden="true">
					<Skeleton shape="line" width="140px" height="24px" />
					<div class="pl-page-rows">
						{#each { length: ROWS } as _, row (row)}
							<Skeleton shape="card" width="100%" height="64px" />
						{/each}
					</div>
				</div>
			{/if}
			<span class="sr-only">{label}</span>
		</div>
	</ShellMain>
{:else}
	<div role="status" aria-busy="true" aria-live="polite" class="flex w-full min-w-0 flex-col gap-4 px-4 py-6 lg:px-14 lg:py-8" data-page-loading>
		<div class="flex flex-col gap-2" aria-hidden="true">
			<span class="h-7 w-48 max-w-full rounded-sm shimmer"></span>
			<span class="h-3 w-72 max-w-full rounded-2xs shimmer"></span>
		</div>
		<div class="flex flex-col gap-2.5" aria-hidden="true">
			{#each { length: ROWS } as _, row (row)}
				<div class="flex items-center gap-3 rounded-md p-4 outline -outline-offset-1 outline-border">
					<span class="size-8 shrink-0 rounded-sm shimmer"></span>
					<span class="flex min-w-0 flex-1 flex-col gap-1.5">
						<span class="h-2.5 w-35 max-w-full rounded-2xs shimmer"></span>
						<span class="h-2 w-full rounded-2xs shimmer"></span>
					</span>
				</div>
			{/each}
		</div>
		<span class="font-mono text-label text-text-3">{label}</span>
	</div>
{/if}

<style>
	.pl-stage {
		display: flex;
		min-height: 0;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		padding: 14px 20px 20px;
	}

	.pl-stage[data-kind='home'] {
		align-items: center;
		justify-content: center;
		padding: 24px;
	}

	.pl-stage[data-kind='page'] {
		padding: 0;
	}

	.pl-page {
		display: flex;
		width: 100%;
		max-width: 1144px;
		margin-inline: auto;
		flex-direction: column;
		gap: 30px;
		padding: 46px 32px 0;
	}

	.pl-page-rows {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.pl-top-center {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 6px;
		padding-bottom: 12px;
	}

	.pl-messages {
		flex: 1;
		min-height: 0;
		width: 100%;
		max-width: 720px;
		margin: 0 auto;
		display: flex;
		flex-direction: column;
		justify-content: flex-end;
		gap: 24px;
		padding-bottom: 24px;
	}

	.pl-bubble-right {
		display: flex;
		justify-content: flex-end;
	}

	.pl-reply-left {
		display: flex;
		flex-direction: column;
		gap: 10px;
		max-width: 520px;
	}

	.pl-reply-head {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.pl-composer-dock {
		width: 100%;
		max-width: 720px;
		margin: 0 auto;
	}

	.pl-home-center {
		width: 100%;
		max-width: 640px;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 14px;
	}

	.pl-home-box {
		width: 100%;
		margin-top: 8px;
	}

	.pl-home-chips {
		display: flex;
		flex-wrap: wrap;
		justify-content: center;
		gap: 8px;
	}

	@media (max-width: 768px) {
		.pl-page {
			gap: 20px;
			padding: 18px 16px 0;
		}
	}
</style>
