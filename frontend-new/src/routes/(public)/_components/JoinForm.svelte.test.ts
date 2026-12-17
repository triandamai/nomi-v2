import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import '$lib/ui/tokens.css';
import JoinForm from './JoinForm.svelte';

type TurnstileCallbacks = {
	callback?: (token: string) => void;
	'expired-callback'?: () => void;
	'error-callback'?: () => void;
};

function mountHost(width = 640, theme: 'light' | 'dark' = 'light'): HTMLElement {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	host.setAttribute('data-theme', theme);
	host.style.width = `${width}px`;
	document.body.append(host);
	return host;
}

describe('JoinForm Turnstile dialog', () => {
	afterEach(() => {
		delete (window as Window & { turnstile?: unknown }).turnstile;
		vi.restoreAllMocks();
		document.body.innerHTML = '';
	});

	it('keeps the page clean by not rendering Turnstile inline before submit', async () => {
		const renderSpy = vi.fn(() => 'widget-1');
		(window as Window & { turnstile?: unknown }).turnstile = {
			render: renderSpy,
			reset: vi.fn(),
			remove: vi.fn(),
		};

		const host = mountHost();
		render(JoinForm, {
			target: host,
			props: { open: true, turnstileSiteKey: '0x4AAAAAA_test_site_key' },
		});

		expect(renderSpy).not.toHaveBeenCalled();
		expect(document.querySelector('[role="dialog"]')).toBeNull();
	});

	it('validates email before opening the captcha dialog', async () => {
		const renderSpy = vi.fn(() => 'widget-1');
		(window as Window & { turnstile?: unknown }).turnstile = {
			render: renderSpy,
			reset: vi.fn(),
			remove: vi.fn(),
		};

		const host = mountHost();
		render(JoinForm, {
			target: host,
			props: { open: true, turnstileSiteKey: '0x4AAAAAA_test_site_key' },
		});

		const submitButton = host.querySelector('button[type="submit"]') as HTMLButtonElement;
		submitButton.click();

		await vi.waitFor(() => {
			expect(host.textContent).toMatch(/email/i);
		});
		expect(renderSpy).not.toHaveBeenCalled();
		expect(document.querySelector('[role="dialog"]')).toBeNull();
	});

	it('opens the Turnstile captcha inside a dialog on submit and submits once verified', async () => {
		let captured: TurnstileCallbacks | undefined;
		const renderSpy = vi.fn((container: HTMLElement, options: TurnstileCallbacks) => {
			captured = options;
			const fake = document.createElement('div');
			fake.setAttribute('data-testid', 'fake-turnstile');
			container.append(fake);
			return 'widget-1';
		});
		const removeSpy = vi.fn();
		(window as Window & { turnstile?: unknown }).turnstile = {
			render: renderSpy,
			reset: vi.fn(),
			remove: removeSpy,
		};

		const fetchSpy = vi.spyOn(globalThis, 'fetch').mockResolvedValue(
			new Response(JSON.stringify({ type: 'failure', status: 400, data: '[{"problem":1},"captcha_failed"]' }), {
				status: 200,
				headers: { 'content-type': 'application/json' },
			}),
		);

		const host = mountHost();
		render(JoinForm, {
			target: host,
			props: { open: true, email: 'budi@warungkopi.id', turnstileSiteKey: '0x4AAAAAA_test_site_key' },
		});

		const submitButton = host.querySelector('button[type="submit"]') as HTMLButtonElement;
		submitButton.click();

		await vi.waitFor(() => {
			expect(document.querySelector('[role="dialog"]')).not.toBeNull();
			expect(renderSpy).toHaveBeenCalledTimes(1);
		});
		expect(fetchSpy).not.toHaveBeenCalled();

		const dialog = document.querySelector('[role="dialog"]')!;
		expect(dialog.querySelector('[data-testid="fake-turnstile"]')).not.toBeNull();
		expect(dialog.closest('.nv-dlg-backdrop')?.parentElement).toBe(host);

		captured?.callback?.('verified-turnstile-token');

		const joinCalls = () => fetchSpy.mock.calls.filter(([url]) => String(url).includes('/waitlist?/join'));

		await vi.waitFor(() => {
			expect(document.querySelector('[role="dialog"]')).toBeNull();
			expect(joinCalls()).toHaveLength(1);
		});

		const [, init] = joinCalls()[0];
		const body = init?.body as FormData;
		expect(body.get('turnstile_token')).toBe('verified-turnstile-token');
		expect(body.get('email')).toBe('budi@warungkopi.id');
		expect(removeSpy).toHaveBeenCalledWith('widget-1');
	});

	it('closes the captcha dialog on cancel without submitting', async () => {
		const renderSpy = vi.fn(() => 'widget-2');
		(window as Window & { turnstile?: unknown }).turnstile = {
			render: renderSpy,
			reset: vi.fn(),
			remove: vi.fn(),
		};
		const fetchSpy = vi.spyOn(globalThis, 'fetch');

		const host = mountHost();
		render(JoinForm, {
			target: host,
			props: { open: true, email: 'budi@warungkopi.id', turnstileSiteKey: '0x4AAAAAA_test_site_key' },
		});

		const submitButton = host.querySelector('button[type="submit"]') as HTMLButtonElement;
		submitButton.click();

		await vi.waitFor(() => {
			expect(document.querySelector('[role="dialog"]')).not.toBeNull();
		});

		const cancelBtn = page.getByRole('button', { name: /cancel|batal/i });
		await cancelBtn.click();

		await vi.waitFor(() => {
			expect(document.querySelector('[role="dialog"]')).toBeNull();
		});
		expect(fetchSpy).not.toHaveBeenCalled();
	});
});
