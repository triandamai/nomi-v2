import { createRawSnippet } from 'svelte';
import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import '$lib/ui/tokens.css';
import AuthShell from '../shells/AuthShell.svelte';
import AuthCard from './AuthCard.svelte';
import AuthStep from './AuthStep.svelte';

function inRoot(theme: 'dark' | 'light' = 'dark'): HTMLElement {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	host.setAttribute('data-theme', theme);
	host.style.width = '380px';
	document.body.append(host);
	return host;
}

describe('AuthStep & AuthCard craft checks', () => {
	it('keeps the role="status" live region mounted even before a notice arrives', async () => {
		const host = inRoot();
		const { rerender } = await render(AuthStep, { target: host, props: { title: 'Masuk' } });
		const live = host.querySelector('[role="status"]');
		expect(live).not.toBeNull();
		expect(live?.textContent?.trim()).toBe('');
		await rerender({ title: 'Masuk', notice: 'Kata sandi sudah diubah.' });
		expect(live?.textContent?.trim()).toBe('Kata sandi sudah diubah.');
		host.remove();
	});

	it('renders AuthCard primary and Google CTAs at >= 44px height', async () => {
		const host = inRoot('light');
		await render(AuthCard, {
			target: host,
			props: {
				method: 'code',
				copy: {
					title: 'Masuk atau buat akun',
					subtitle: 'Kami kirim kode 6 digit.',
					email: 'Email',
					emailPlaceholder: 'cth. budi@warungkopi.id',
					password: 'Kata sandi',
					submit: 'Lanjutkan dengan email',
					submitting: 'Mengirim kode…',
					or: 'atau',
				},
				google: { label: 'Lanjutkan dengan Google', action: '/auth/google', fields: {} },
			},
		});
		const googleBtn = page.getByRole('button', { name: 'Lanjutkan dengan Google' }).element();
		const emailBtn = page.getByRole('button', { name: 'Lanjutkan dengan email' }).element();
		expect(googleBtn.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
		expect(emailBtn.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
		host.remove();
	});

	it('marks the active onboarding step counter with aria-current="step"', async () => {
		const host = inRoot('dark');
		const content = createRawSnippet(() => ({ render: () => '<p>Step</p>' }));
		await render(AuthShell, {
			target: host,
			props: {
				layout: 'steps',
				homeHref: '/',
				homeLabel: 'Nomi',
				progress: { step: 2, total: 5, label: 'Langkah 2 dari 5' },
				children: content,
			},
		});
		const stepLabel = page.getByText('Langkah 2 dari 5');
		await expect.element(stepLabel).toHaveAttribute('aria-current', 'step');
		host.remove();
	});

	it('renders AuthShell editorial with a single heading and no duplicate mobile lead title', async () => {
		const host = inRoot('dark');
		const content = createRawSnippet(() => ({ render: () => '<h1>Masuk atau buat akun</h1>' }));
		await render(AuthShell, {
			target: host,
			props: {
				layout: 'editorial',
				homeHref: '/',
				homeLabel: 'Nomi',
				crew: [{ agent: 'koda', name: 'Koda', role: 'Builder' }],
				children: content,
			},
		});
		expect(host.querySelectorAll('h1')).toHaveLength(1);
		expect(host.querySelector('.as-lead')).toBeNull();
		host.remove();
	});
});
