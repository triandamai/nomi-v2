import { createRawSnippet } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';
import ChatTurn from './ChatTurn.svelte';

const hosts: HTMLElement[] = [];

function inRoot(width = 640, theme: 'dark' | 'light' = 'dark'): HTMLElement {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	host.setAttribute('data-theme', theme);
	host.style.width = `${width}px`;
	document.body.append(host);
	hosts.push(host);
	return host;
}

afterEach(() => {
	while (hosts.length) hosts.pop()?.remove();
});

describe('ChatTurn', () => {
	it('renders sanitized markdown html via Prose on assistant turns and supports custom body snippet', async () => {
		await page.viewport(1280, 800);
		const onCopy = vi.fn();
		const host = inRoot(640, 'dark');
		await render(ChatTurn, {
			target: host,
			props: {
				sender: 'assistant',
				agent: 'koda',
				speaker: 'Koda',
				role: 'Builder',
				elapsed: '2.4s',
				html: '<p>Built <strong>QRIS receipt</strong>.</p><pre class="shiki"><code><span>const ok = true;</span></code></pre>',
				onCopy,
			},
		});

		expect(host.querySelector('.nv-prose')).not.toBeNull();
		expect(host.querySelector('pre[data-nv-scroll]')).not.toBeNull();
		await userEvent.click(page.getByRole('button', { name: 'Copy reply' }));
		expect(onCopy).toHaveBeenCalledTimes(1);
		host.remove();

		const slotHost = inRoot(640, 'light');
		const body = createRawSnippet(() => ({
			render: () => '<div data-custom-body>Custom rendered turn</div>',
		}));
		await render(ChatTurn, {
			target: slotHost,
			props: { sender: 'assistant', body },
		});
		expect(slotHost.querySelector('[data-custom-body]')?.textContent).toBe('Custom rendered turn');
	});

	it('renders teammate attribution with initials and peer tone for collaborative build chat', async () => {
		await page.viewport(1280, 800);
		const host = inRoot(640, 'dark');
		await render(ChatTurn, {
			target: host,
			props: {
				sender: 'user',
				text: 'Bisa tambahkan diskon 10% untuk member?',
				time: '14:12',
				author: { name: 'Sari', initials: 'SW', tone: 'teal' },
			},
		});

		expect(host.textContent).toContain('Sari');
		expect(host.textContent).toContain('SW');
		expect(host.textContent).toContain('Bisa tambahkan diskon 10% untuk member?');
		expect(host.querySelector('[data-author-tone="teal"]')).not.toBeNull();
	});

	it('keeps follow-ups >=44px tall and zero horizontal overflow at 360px and 320px', async () => {
		await page.viewport(390, 844);
		for (const width of [360, 320]) {
			const host = inRoot(width, 'light');
			await render(ChatTurn, {
				target: host,
				props: {
					sender: 'assistant',
					html: '<p>Siap! Cek tautan https://warungkopinusantara.co.id/cabang/kemang-timur/struk/20261219-0048</p><pre><code>const veryLongSnippet = "12345678901234567890123456789012345678901234567890";</code></pre>',
					followUps: ['Tambahkan tombol cetak struk Bluetooth'],
				},
			});
			const followUp = host.querySelector('.ct-followup') as HTMLElement;
			expect(followUp.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
			expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);
			host.remove();
		}
	});
});
