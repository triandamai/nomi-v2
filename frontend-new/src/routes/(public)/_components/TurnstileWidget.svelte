<script lang="ts">
	import { onMount } from 'svelte';

	type TurnstileApi = {
		render: (
			container: HTMLElement,
			options: {
				sitekey: string;
				theme?: 'light' | 'dark' | 'auto';
				callback?: (token: string) => void;
				'expired-callback'?: () => void;
				'error-callback'?: () => void;
			},
		) => string;
		reset: (widgetId?: string) => void;
		remove: (widgetId?: string) => void;
	};

	type Props = {
		siteKey: string;
		theme?: 'light' | 'dark' | 'auto';
		token?: string;
		resetKey?: number;
		onVerify?: (token: string) => void;
		onError?: () => void;
	};

	let { siteKey, theme = 'auto', token = $bindable(''), resetKey = 0, onVerify, onError }: Props = $props();

	let container: HTMLDivElement | undefined = $state();
	let widgetId: string | undefined = $state();
	let lastReset = 0;

	const SCRIPT_URL = 'https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit';

	const api = () => (window as Window & { turnstile?: TurnstileApi }).turnstile;

	function ensureTurnstileScript(onFailed: () => void) {
		if (api()) return;
		const existing = document.querySelector<HTMLScriptElement>('script[data-nomi-turnstile="1"]');
		if (existing) return;
		const script = document.createElement('script');
		script.src = SCRIPT_URL;
		script.async = true;
		script.defer = true;
		script.dataset.nomiTurnstile = '1';
		script.onerror = onFailed;
		document.head.appendChild(script);
	}

	$effect(() => {
		if (resetKey > lastReset) {
			lastReset = resetKey;
			token = '';
			if (widgetId) api()?.reset(widgetId);
		}
	});

	onMount(() => {
		if (!siteKey) return;
		let cancelled = false;
		let attempts = 0;
		ensureTurnstileScript(() => {
			if (!cancelled) onError?.();
		});
		const mountWidget = () => {
			if (cancelled || !container) return;
			const turnstile = api();
			if (!turnstile) {
				if (attempts < 40) {
					attempts += 1;
					setTimeout(mountWidget, 250);
				} else {
					onError?.();
				}
				return;
			}
			widgetId = turnstile.render(container, {
				sitekey: siteKey,
				theme,
				callback: (value) => {
					token = value;
					onVerify?.(value);
				},
				'expired-callback': () => {
					token = '';
				},
				'error-callback': () => {
					token = '';
					onError?.();
				},
			});
		};
		mountWidget();
		return () => {
			cancelled = true;
			if (widgetId) api()?.remove(widgetId);
		};
	});
</script>

{#if siteKey}
	<div class="ts-box" bind:this={container}></div>
{/if}

<style>
	.ts-box {
		display: flex;
		width: 100%;
		min-height: 65px;
		align-items: center;
		justify-content: center;
		overflow-x: auto;
	}
</style>
