import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';
import BuildConsole, { type ConsoleLine } from './BuildConsole.svelte';

const hosts: HTMLElement[] = [];

function inRoot(width = 760, theme: 'dark' | 'light' = 'dark'): HTMLElement {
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

describe('BuildConsole', () => {
	it('defaults to collapsed, expands on click, supports warn level, and wires Copy, Clear, and Ask Koda to fix', async () => {
		await page.viewport(1280, 800);
		const onClear = vi.fn();
		const onCopy = vi.fn();
		const onFix = vi.fn();
		const lines: ConsoleLine[] = [
			{ time: '14:04:01', level: 'info', text: 'Preparing preview environment' },
			{ time: '14:04:02', level: 'warn', text: 'Image missing alt text on MenuCard' },
			{ time: '14:04:03', level: 'err', text: 'TypeError: Cannot read price of undefined' },
		];

		const host = inRoot(720, 'dark');
		await render(BuildConsole, {
			target: host,
			props: { lines, onClear, onCopy, onFix },
		});

		const toggle = host.querySelector('.bc-bar') as HTMLButtonElement;
		expect(toggle.getAttribute('aria-expanded')).toBe('false');
		expect(host.querySelector('.bc-body')).toBeNull();
		expect(host.textContent).toContain('1 error');

		const fixBtn = page.getByRole('button', { name: 'Ask Koda to fix' });
		await expect.element(fixBtn).toBeVisible();
		await userEvent.click(fixBtn);
		expect(onFix).toHaveBeenCalledWith([lines[2]]);

		await userEvent.click(page.elementLocator(toggle));
		expect(toggle.getAttribute('aria-expanded')).toBe('true');
		expect(host.querySelector('[data-level="warn"]')).not.toBeNull();
		expect(host.querySelector('[data-level="err"]')).not.toBeNull();

		const copyBtn = host.querySelector('.bc-copy') as HTMLElement;
		const widthBefore = Math.round(copyBtn.getBoundingClientRect().width);
		await userEvent.click(page.elementLocator(copyBtn));
		expect(onCopy).toHaveBeenCalledTimes(1);
		expect(Math.round(copyBtn.getBoundingClientRect().width)).toBe(widthBefore);

		await userEvent.click(page.getByRole('button', { name: 'Clear' }));
		expect(onClear).toHaveBeenCalledTimes(1);
	});

	it('renders plain emptyLabel when opened with no lines', async () => {
		await page.viewport(1280, 800);
		const host = inRoot(640, 'light');
		await render(BuildConsole, {
			target: host,
			props: { open: true, lines: [], emptyLabel: 'No build logs yet.' },
		});
		expect(host.textContent).toContain('No build logs yet.');
		expect(host.textContent).not.toContain('warung-kopi');
	});

	it('keeps >=44px mobile controls and traps long log lines inside data-nv-scroll at 360px and 320px', async () => {
		await page.viewport(390, 844);
		for (const width of [360, 320]) {
			const host = inRoot(width, 'dark');
			await render(BuildConsole, {
				target: host,
				props: {
					open: true,
					lines: [
						{
							time: '14:04:03',
							level: 'err',
							text: 'Unhandled failure at https://warungkopinusantara.co.id/assets/bundle-verylongunbreakablesegment-1234567890.js:44:12',
						},
					],
					onCopy: vi.fn(),
					onClear: vi.fn(),
					onFix: vi.fn(),
				},
			});

			const bar = host.querySelector('.bc-bar') as HTMLElement;
			expect(bar.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);

			const actionBtns = Array.from(host.querySelectorAll('.bc-actions button')) as HTMLElement[];
			expect(actionBtns.length).toBeGreaterThanOrEqual(2);
			for (const btn of actionBtns) {
				expect(btn.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
			}

			const scrollBody = host.querySelector('[data-nv-scroll]') as HTMLElement;
			expect(scrollBody).not.toBeNull();
			expect(scrollBody.getAttribute('tabindex')).toBe('0');
			expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);
			host.remove();
		}
	});

	it('stretches a lone secondary action (Copy + Ask Koda to fix without Clear) full-width on mobile', async () => {
		await page.viewport(390, 844);
		for (const width of [360, 320]) {
			const host = inRoot(width, 'dark');
			await render(BuildConsole, {
				target: host,
				props: {
					open: true,
					lines: [{ time: '14:04:03', level: 'err', text: 'Cannot read totalAmount of undefined' }],
					onCopy: vi.fn(),
					onFix: vi.fn(),
				},
			});

			const copyBtn = host.querySelector('.bc-copy') as HTMLElement;
			const fixBtn = host.querySelector('.bc-fix') as HTMLElement;
			expect(copyBtn.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
			expect(Math.abs(copyBtn.getBoundingClientRect().width - fixBtn.getBoundingClientRect().width)).toBeLessThanOrEqual(2);
			expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);
			host.remove();
		}
	});
});
