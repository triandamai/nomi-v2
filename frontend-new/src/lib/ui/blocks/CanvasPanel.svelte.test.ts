import '$lib/ui/tokens.css';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { demoEditing, demoPart } from '$lib/canvas/panel/demo';
import CanvasPanel from './CanvasPanel.svelte';

function host(width: number) {
	const root = document.createElement('div');
	root.setAttribute('data-nv-root', '');
	root.style.cssText = `width: ${width}px; height: 700px`;
	document.body.append(root);
	return root;
}
const open = async (editing: ReturnType<typeof demoEditing>, more: Record<string, unknown> = {}, width = 280) => {
	const onclose = vi.fn();
	const onask = vi.fn();
	await render(CanvasPanel, { target: host(width), props: { editing, onclose, onask, ...more } });
	return { onclose, onask };
};

describe('CanvasPanel', () => {
	beforeEach(async () => {
		document.body.replaceChildren();
		await page.viewport(900, 800);
	});

	it('changes the text of the part that was clicked', async () => {
		const editing = demoEditing();
		await open(editing);
		editing.hear(demoPart());
		await userEvent.fill(page.getByRole('textbox', { name: 'Text' }), 'Beli sekarang');
		expect(editing.unsaved.map((one) => one.change)).toEqual([{ kind: 'text', from: 'Pesan sekarang', to: 'Beli sekarang' }]);
	});

	it('changes size, colour, corners and spacing', async () => {
		const editing = demoEditing();
		await open(editing);
		editing.hear(demoPart());
		await userEvent.click(page.getByRole('button', { name: 'Size: more' }));
		await userEvent.click(page.getByRole('button', { name: 'Corners: less' }));
		await userEvent.click(page.getByRole('group', { name: 'Text colour' }).getByRole('button', { name: 'White' }));
		await userEvent.selectOptions(page.getByRole('combobox', { name: 'Thickness' }), 'Bold');
		expect(editing.unsaved[0].change).toMatchObject({ kind: 'style', set: { size: 'base', radius: 'md', color: 'white', weight: 'bold' } });
		await expect.element(page.getByText('16 px').first()).toBeVisible();
	});

	it('says what it can’t change, and hands it to Koda', async () => {
		const editing = demoEditing({ look: { text: 'data', style: false, order: false, fromData: true } });
		const { onask } = await open(editing);
		editing.hear(demoPart());
		await expect.element(page.getByText('This comes from your app’s data, so change it there.')).toBeVisible();
		expect(page.getByRole('textbox').elements()).toHaveLength(0);
		await userEvent.click(page.getByRole('button', { name: 'Ask Koda' }));
		expect(onask).toHaveBeenCalledOnce();
	});

	it('changes the whole app’s look when nothing is chosen', async () => {
		const editing = demoEditing();
		await open(editing);
		const main = page.getByLabelText('Main colour');
		await expect.element(main).toHaveValue('#0f766e');
		(main.element() as HTMLInputElement).value = '#fde68a';
		main.element().dispatchEvent(new Event('input', { bubbles: true }));
		expect(editing.themeSet.colours?.primary.light).toBe('#fde68a');
		await expect.element(page.getByText('Text on “Main colour” is hard to read.')).toBeVisible();
		await userEvent.click(page.getByRole('button', { name: 'Fix' }).first());
		await expect.element(page.getByText('Text on “Main colour” is hard to read.')).not.toBeInTheDocument();
		await userEvent.selectOptions(page.getByRole('combobox', { name: 'Heading font' }), 'Lora');
		expect(editing.themeSet.heading).toBe('Lora');
	});

	it('an app without its own colours says so', async () => {
		await open(demoEditing({ theme: null }));
		await expect.element(page.getByText('Colours and fonts for the whole app can’t be changed here yet.')).toBeVisible();
	});

	it('the list lights up the same part, and choosing there opens it', async () => {
		const send = vi.fn();
		await open(demoEditing({ send }));
		await userEvent.click(page.getByRole('radio', { name: 'List' }));
		await userEvent.hover(page.getByRole('button', { name: /Es kopi gula aren/ }));
		expect(send).toHaveBeenLastCalledWith({ type: 'nomi:canvas-hover', key: 'demo-5' });
		await userEvent.click(page.getByRole('button', { name: /Es kopi gula aren/ }));
		expect(send).toHaveBeenLastCalledWith({ type: 'nomi:canvas-pick', key: 'demo-5' });
	});

	it('moves, copies, hides and removes', async () => {
		const editing = demoEditing();
		await open(editing);
		editing.hear(demoPart());
		await userEvent.click(page.getByRole('button', { name: 'Move down' }));
		await userEvent.click(page.getByRole('button', { name: 'Duplicate' }));
		await userEvent.click(page.getByRole('button', { name: 'Hide' }));
		expect(editing.count).toBe(3);
		await userEvent.click(page.getByRole('button', { name: 'Remove' }));
		expect(editing.unsaved.map((one) => one.change.kind)).toEqual(['remove']);
		await expect.element(page.getByLabelText('Main colour')).toBeVisible();
	});

	it('changes something on phones only, and makes it the same again', async () => {
		const editing = demoEditing();
		await open(editing);
		editing.hear(demoPart());
		await userEvent.click(page.getByRole('radio', { name: 'Phone only' }));
		await userEvent.click(page.getByRole('button', { name: 'Size: less' }));
		await expect.element(page.getByText('Size is different on phones.')).toBeVisible();
		await userEvent.click(page.getByRole('button', { name: 'Make the same' }));
		expect(editing.differs).toEqual([]);
	});

	it('a new picture can be uploaded, and a wrong file is explained', async () => {
		const addPicture = vi.fn(async () => ({ failed: 415 }));
		const editing = demoEditing({ look: { text: 'none', picture: true }, api: { addPicture } });
		await open(editing);
		editing.hear(demoPart({ tag: 'img', kind: 'image', text: null, src: '/images/kopi.png' }));
		await userEvent.upload(page.getByLabelText('Upload a picture'), new File(['x'], 'daftar.pdf', { type: 'application/pdf' }));
		await expect.element(page.getByRole('alert')).toHaveTextContent('Use a PNG, JPG, WebP, GIF, AVIF or SVG picture.');
	});

	it('it works with only a keyboard', async () => {
		const editing = demoEditing();
		const { onclose } = await open(editing);
		editing.hear(demoPart({ byKey: true }));
		await expect.element(page.getByRole('textbox', { name: 'Text' })).toHaveFocus();
		await userEvent.keyboard('{Escape}');
		expect(editing.chosen).toBeNull();
		await userEvent.click(page.getByRole('button', { name: 'Done' }));
		expect(onclose).toHaveBeenCalledOnce();
	});

	it('the keyboard never covers the text field', async () => {
		await page.viewport(390, 844);
		const editing = demoEditing();
		await open(editing, { phone: true }, 390);
		const sheet = document.querySelector<HTMLElement>('[data-nv-root]')!;
		sheet.style.display = 'flex';
		sheet.style.height = '340px';
		editing.hear(demoPart());
		const field = page.getByRole('textbox', { name: 'Text' });
		await userEvent.click(field);
		sheet.style.height = '190px';
		await page.viewport(390, 508);
		const isWhole = () => {
			const { top, bottom } = field.element().getBoundingClientRect();
			const box = document.querySelector('.cp-body')!.getBoundingClientRect();
			return top >= box.top - 1 && bottom <= box.bottom + 1;
		};
		await expect.poll(isWhole).toBe(true);
	});

	it('fits a small phone with full touch targets and nothing cut off', async () => {
		await page.viewport(320, 640);
		const editing = demoEditing();
		await open(editing, { phone: true }, 320);
		await expect.element(page.getByText('Tap any part of your app to change it.')).toBeVisible();
		editing.hear(demoPart({ name: 'Pesan sekarang juga untuk sore yang panjang sekali', repeats: 6 }));
		await expect.element(page.getByText('Used in 6 places. They all change.')).toBeVisible();
		const panel = document.querySelector('.cp') as HTMLElement;
		expect(panel.scrollWidth).toBeLessThanOrEqual(panel.clientWidth);
		for (const button of panel.querySelectorAll('button')) if (button.checkVisibility()) expect(button.getBoundingClientRect().height, button.ariaLabel ?? button.textContent ?? '').toBeGreaterThanOrEqual(36);
	});
});
