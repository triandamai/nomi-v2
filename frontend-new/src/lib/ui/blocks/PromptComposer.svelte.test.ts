import { createRawSnippet } from 'svelte';
import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';
import PromptComposer from './PromptComposer.svelte';

function inRoot(): HTMLElement {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	host.style.width = '100%';
	host.style.maxWidth = '680px';
	document.body.append(host);
	return host;
}

describe('PromptComposer', () => {
	it('switches CTA label across App, Deck, and Chat modes and preserves draft when clearOnSubmit is false', async () => {
		await page.viewport(900, 720);
		const onsubmit = vi.fn();
		await render(PromptComposer, {
			target: inRoot(),
			props: { clearOnSubmit: false, onsubmit },
		});

		await expect.element(page.getByRole('button', { name: 'Ask Nomi' })).toBeDisabled();
		await page.getByRole('radio', { name: 'App' }).click();
		await expect.element(page.getByRole('button', { name: 'Build app' })).toBeVisible();
		await page.getByRole('radio', { name: 'Deck' }).click();
		await expect.element(page.getByRole('button', { name: 'Create deck' })).toBeVisible();

		const field = page.getByRole('textbox', { name: 'Prompt' });
		await userEvent.fill(field, 'Kasir kopi QRIS');
		await page.getByRole('button', { name: 'Create deck' }).click();

		expect(onsubmit).toHaveBeenCalledWith({ text: 'Kasir kopi QRIS', mode: 'presentation' });
		await expect.element(field).toHaveValue('Kasir kopi QRIS');
	});

	it('respects enterSends=false so Enter inserts a newline without submitting', async () => {
		await page.viewport(900, 720);
		const onsubmit = vi.fn();
		await render(PromptComposer, {
			target: inRoot(),
			props: { enterSends: false, onsubmit },
		});

		const field = page.getByRole('textbox', { name: 'Prompt' });
		await userEvent.click(field);
		await userEvent.type(field, 'Line one{Enter}Line two');
		expect(onsubmit).not.toHaveBeenCalled();
		await expect.element(field).toHaveValue('Line one\nLine two');
	});

	it('collapses attach and mode picker into a single-row mobile + menu under 620px', async () => {
		await page.viewport(390, 844);
		const host = inRoot();
		host.style.maxWidth = '360px';
		const onattach = vi.fn();
		await render(PromptComposer, {
			target: host,
			props: { onattach },
		});

		await page.getByRole('button', { name: 'Attach file or choose mode' }).click();
		await expect.element(page.getByRole('button', { name: 'Attach', exact: true })).toBeVisible();
		await page.getByRole('button', { name: 'App', exact: true }).click();
		await expect.element(page.getByRole('button', { name: 'App', exact: true })).toBeVisible();
		await page.getByRole('button', { name: 'Attach file or choose mode' }).click();
		await page.getByRole('button', { name: 'Attach', exact: true }).click();
		expect(onattach).toHaveBeenCalledTimes(1);
	});

	it('closes mobile ModelPicker and + bottom sheets cleanly without ghost-click reopening when tapping scrim over trigger', async () => {
		await page.viewport(390, 844);
		const host = inRoot();
		host.style.maxWidth = '360px';
		await render(PromptComposer, { target: host });

		const modelTrigger = page.getByRole('button', { name: /DeepSeek V4 Flash/i });
		await modelTrigger.click();
		const modelMenu = page.getByRole('menu', { name: 'Choose model and reasoning' });
		await expect.element(modelMenu).toBeVisible();

		const mpScrim = document.querySelector<HTMLElement>('.mp-scrim');
		expect(mpScrim).not.toBeNull();
		await page.elementLocator(mpScrim!).click({ position: { x: 120, y: 80 } });
		await expect.element(modelMenu).not.toBeInTheDocument();

		const plusBtn = page.getByRole('button', { name: 'Attach file or choose mode' });
		await plusBtn.click();
		const plusDialog = page.getByRole('dialog', { name: 'Attach and mode' });
		await expect.element(plusDialog).toBeVisible();

		const popScrim = document.querySelector<HTMLElement>('.nv-pop-scrim');
		expect(popScrim).not.toBeNull();
		await page.elementLocator(popScrim!).click({ position: { x: 24, y: 80 } });
		await expect.element(plusDialog).not.toBeInTheDocument();
	});

	it('hides App/Deck/Chat mode pills when showModes is false and triggers direct attach on mobile', async () => {
		await page.viewport(900, 720);
		const deskHost = inRoot();
		await render(PromptComposer, {
			target: deskHost,
			props: { showModes: false },
		});
		expect(deskHost.querySelector('[role="radiogroup"]')).toBeNull();
		deskHost.remove();

		await page.viewport(390, 844);
		const mobHost = inRoot();
		mobHost.style.maxWidth = '320px';
		const onattach = vi.fn();
		await render(PromptComposer, {
			target: mobHost,
			props: { showModes: false, onattach },
		});
		await page.getByRole('button', { name: 'Attach file' }).click();
		expect(onattach).toHaveBeenCalledTimes(1);
		expect(mobHost.scrollWidth).toBeLessThanOrEqual(mobHost.clientWidth);
		mobHost.remove();
	});

	it('shows a Stop button calling onstop while running without overflowing at 320px', async () => {
		await page.viewport(900, 720);
		const onstop = vi.fn();
		const onsubmit = vi.fn();
		const deskHost = inRoot();
		await render(PromptComposer, {
			target: deskHost,
			props: { running: true, onstop, onsubmit, value: 'Still typing' },
		});
		const stopBtn = page.getByRole('button', { name: /Stop/i });
		await expect.element(stopBtn).toBeVisible();
		await stopBtn.click();
		expect(onstop).toHaveBeenCalledTimes(1);
		expect(onsubmit).not.toHaveBeenCalled();
		deskHost.remove();

		await page.viewport(390, 844);
		const mobHost = inRoot();
		mobHost.style.maxWidth = '320px';
		await render(PromptComposer, {
			target: mobHost,
			props: { running: true, onstop: vi.fn(), showModes: false },
		});
		expect(mobHost.scrollWidth).toBeLessThanOrEqual(mobHost.clientWidth);
		mobHost.remove();
	});

	it('offers Build or Plan only for an app, and starts in Build', async () => {
		await page.viewport(900, 720);
		const onsubmit = vi.fn();
		await render(PromptComposer, { target: inRoot(), props: { plans: true, labels: { planApp: 'Make a plan' }, onsubmit } });
		const picker = page.getByRole('button', { name: 'How Koda works on it' });
		await expect.element(picker).not.toBeInTheDocument();
		await page.getByRole('radio', { name: 'App' }).click();
		await expect.element(picker).toHaveTextContent('Build');
		await picker.click();
		await page.getByRole('menuitemradio', { name: 'Plan' }).click();
		await expect.element(page.getByRole('button', { name: 'Make a plan' })).toBeVisible();
		await page.getByRole('textbox', { name: 'Prompt' }).fill('Kasir kopi');
		await page.getByRole('button', { name: 'Make a plan' }).click();
		expect(onsubmit).toHaveBeenCalledExactlyOnceWith({ text: 'Kasir kopi', mode: 'web', buildMode: 'plan' });
	});

	it('has no Build or Plan where new apps are still made the old way', async () => {
		await page.viewport(900, 720);
		await render(PromptComposer, { target: inRoot(), props: { mode: 'web' } });
		await expect.element(page.getByRole('button', { name: 'How Koda works on it' })).not.toBeInTheDocument();
	});

	it.each([320, 390])('keeps the picker inside the box at %i wide', async (width) => {
		await page.viewport(width, 720);
		const host = inRoot();
		host.style.width = `${width - 32}px`;
		await render(PromptComposer, { target: host, props: { plans: true, mode: 'web', buildMode: 'plan', models: [{ id: 'a', name: 'Claude Sonnet 5.6', provider: 'nomi' }] as never, selectedModel: 'a' } });
		const inner = host.querySelector('[data-nv-composer-inner]')!.getBoundingClientRect();
		for (const button of [...host.querySelectorAll('button')].map((one) => one.getBoundingClientRect()).filter((one) => one.width > 0)) {
			expect(button.left).toBeGreaterThanOrEqual(inner.left);
			expect(button.right).toBeLessThanOrEqual(inner.right);
		}
		const row = [...host.querySelectorAll('.pc-bar button')].map((one) => one.getBoundingClientRect()).filter((one) => one.width > 0);
		for (const [index, button] of row.slice(1).entries()) expect(button.left).toBeGreaterThanOrEqual(row[index].right);
		const trigger = host.querySelector('.mp-trigger')!;
		for (const part of [...trigger.children].map((one) => one.getBoundingClientRect()).filter((one) => one.width > 1)) expect(part.right).toBeLessThanOrEqual(trigger.getBoundingClientRect().right);
	});

	it('offers the crew only where someone other than Koda could answer', async () => {
		await page.viewport(900, 720);
		const actions = createRawSnippet(() => ({ render: () => '<button type="button">Mention crew</button>' }));
		await render(PromptComposer, { target: inRoot(), props: { plans: true, labels: {}, actions } });
		const crew = page.getByRole('button', { name: 'Mention crew' });
		await expect.element(crew).toBeVisible();
		await page.getByRole('radio', { name: 'App' }).click();
		await expect.element(crew).not.toBeInTheDocument();
		await page.getByRole('radio', { name: 'Chat' }).click();
		await expect.element(crew).toBeVisible();
	});

	it('keeps the model’s name readable and inside its button beside Build or Plan', async () => {
		await page.viewport(1280, 720);
		const host = inRoot();
		host.style.width = '718px';
		await render(PromptComposer, { target: host, props: { plans: true, mode: 'web', labels: { attach: 'Lampirkan', app: 'Aplikasi', buildApp: 'Buat aplikasi' }, models: [{ id: 'a', name: 'Claude Sonnet 5.6', provider: 'nomi' }] as never, selectedModel: 'a', selectedThinking: 'Medium' } });
		const trigger = host.querySelector('.mp-trigger')!;
		const edge = trigger.getBoundingClientRect();
		for (const part of [...trigger.children].map((one) => one.getBoundingClientRect())) expect(part.right).toBeLessThanOrEqual(edge.right);
		expect(host.querySelector('.mp-trigger-name')!.getBoundingClientRect().width).toBeGreaterThan(36);
	});
});
