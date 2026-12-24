import '$lib/ui/tokens.css';
import { beforeEach, describe, expect, it } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { demoEditing, demoPart } from '$lib/canvas/panel/demo';
import type { EditingApi } from '$lib/canvas/editing.svelte';
import CanvasSaveBar from './CanvasSaveBar.svelte';

const start = async (save?: EditingApi['save'], width = 700) => {
	const root = document.createElement('div');
	root.setAttribute('data-nv-root', '');
	root.style.width = `${width}px`;
	document.body.append(root);
	const editing = demoEditing(save ? { api: { save } } : {});
	await render(CanvasSaveBar, { target: root, props: { editing, onsave: () => void editing.save() } });
	editing.hear(demoPart());
	await expect.poll(() => editing.look).not.toBeNull();
	editing.setText('Beli');
	editing.setStyle('size', 'xl');
	return editing;
};

describe('CanvasSaveBar', () => {
	beforeEach(async () => {
		document.body.replaceChildren();
		await page.viewport(900, 600);
	});

	it('counts, undoes, and puts everything back', async () => {
		const editing = await start();
		await expect.element(page.getByText('2 changes')).toBeVisible();
		await userEvent.click(page.getByRole('button', { name: 'Undo' }));
		await expect.element(page.getByText('1 change')).toBeVisible();
		await userEvent.click(page.getByRole('button', { name: 'Discard' }));
		expect(editing.count).toBe(0);
	});

	it('saves, and says why when it can’t', async () => {
		let status = 503;
		const editing = await start(async (_page, edits) => (status ? { failed: status } : { version: 13, before: 12, saved: edits.map((edit) => edit.id), refused: [] }));
		await userEvent.click(page.getByRole('button', { name: 'Save' }));
		await expect.element(page.getByRole('alert')).toHaveTextContent('Your changes aren’t saved yet. Try again.');
		status = 0;
		await userEvent.click(page.getByRole('button', { name: 'Save' }));
		await expect.poll(() => editing.count).toBe(0);
	});

	it('what Koda changed meanwhile is said by name, and can be dropped', async () => {
		const editing = await start(async (_page, edits) => ({ version: 13, before: 12, saved: [edits[0].id], refused: [{ id: edits[1].id, why: 'changed' }] }));
		await userEvent.click(page.getByRole('button', { name: 'Save' }));
		await expect.element(page.getByText('Koda just changed Button “Pesan sekarang”.')).toBeVisible();
		await userEvent.click(page.getByRole('button', { name: 'Drop' }));
		expect(editing.count).toBe(0);
	});

	it('fits a small phone', async () => {
		await page.viewport(320, 640);
		await start(undefined, 320);
		const bar = document.querySelector('.cs') as HTMLElement;
		expect(bar.scrollWidth).toBeLessThanOrEqual(bar.clientWidth);
	});
});
