<script lang="ts">
	import '$lib/ui/tokens.css';
	import { FilePenLine } from '@lucide/svelte';
	import { browser } from '$app/environment';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';

	type Props = {
		open: boolean;
		draft?: string;
		signInHref: string;
		theme?: 'light' | 'dark' | 'system';
	};

	let { open, draft, signInHref, theme = 'system' }: Props = $props();
	const id = $props.id();

	const resolvedTheme = $derived<'light' | 'dark'>(
		theme === 'light' || theme === 'dark'
			? theme
			: browser && window.matchMedia('(prefers-color-scheme: light)').matches
				? 'light'
				: 'dark',
	);

	function modal(dialog: HTMLDialogElement) {
		dialog.showModal();
		dialog.querySelector<HTMLElement>('a')?.focus();
	}
</script>

{#if open}
	<dialog
		use:modal
		role="alertdialog"
		data-nv-root
		data-theme={resolvedTheme}
		aria-labelledby="{id}-title"
		aria-describedby="{id}-body"
		oncancel={(event) => event.preventDefault()}
		class="mso-dlg"
	>
		<div class="mso-sheet">
			<span class="mso-grab" aria-hidden="true"><span class="mso-grab-bar"></span></span>
			<h2 id="{id}-title" class="mso-title">{m.session_title()}</h2>
			<div class="mso-body">
				<p id="{id}-body" class="mso-text">{m.phone_auth_body()}</p>
				{#if draft}
					<p class="mso-draft">
						<span class="mso-draft-ic"><Icon icon={FilePenLine} size={14} /></span>
						<span class="mso-draft-text">{draft}</span>
						<span class="mso-draft-tag">{m.phone_auth_kept()}</span>
					</p>
				{/if}
				<Button variant="primary" href={signInHref}>
					{m.session_sign_in()}
				</Button>
			</div>
		</div>
	</dialog>
{/if}

<style>
	.mso-dlg[data-nv-root] {
		position: fixed;
		inset: auto 0 0 0;
		margin: 0;
		width: 100%;
		max-width: none;
		max-height: 100dvh;
		border: 0;
		padding: 0;
		background: transparent;
		color: var(--nv-text);
	}

	.mso-dlg::backdrop {
		background: oklch(0 0 0 / 0.52);
		backdrop-filter: blur(4px);
	}

	.mso-sheet {
		display: flex;
		flex-direction: column;
		border-radius: 22px 22px 0 0;
		border-top: 1px solid var(--nv-border-strong);
		background: var(--nv-elevated);
		padding-bottom: calc(16px + env(safe-area-inset-bottom, 0px));
	}

	.mso-grab {
		display: flex;
		height: 20px;
		align-items: center;
		justify-content: center;
	}

	.mso-grab-bar {
		width: 36px;
		height: 4px;
		border-radius: 999px;
		background: var(--nv-border-strong);
	}

	.mso-title {
		margin: 0;
		padding: 2px 18px 10px;
		font-size: 18px;
		font-weight: 600;
		letter-spacing: -0.02em;
		color: var(--nv-text);
	}

	.mso-body {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 0 18px;
	}

	.mso-body :global(.nv-btn) {
		width: 100%;
		min-height: 44px;
	}

	.mso-text {
		margin: 0;
		font-size: 14px;
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.mso-draft {
		margin: 0;
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 10px 12px;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.mso-draft-ic {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-text-3);
	}

	.mso-draft-text {
		min-width: 0;
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 13.5px;
		color: var(--nv-text-2);
	}

	.mso-draft-tag {
		font-family: var(--nv-font-mono);
		font-size: 11px;
		color: var(--nv-text-3);
		flex-shrink: 0;
	}
</style>
