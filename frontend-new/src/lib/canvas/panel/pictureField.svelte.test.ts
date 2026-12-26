import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import '$lib/ui/tokens.css';
import { m } from '$lib/paraglide/messages';
import { Editing, NOT_MADE, type EditingApi } from '../editing.svelte';
import PictureField from './PictureField.svelte';
import { demoPart } from './demo';

const look = { text: null, one: true, style: true, bySize: true, differs: [], hiddenOn: null, link: false, picture: true, up: 0, down: 0, order: false, fromData: false };

async function draw(api: Partial<EditingApi>, src = '/images/kopi.jpg') {
	const target = document.createElement('div');
	target.setAttribute('data-nv-root', '');
	target.style.width = '280px';
	document.body.replaceChildren(target);
	const editing = new Editing(() => {}, { look: async () => look as never, theme: async () => null, save: async () => ({ failed: 0 }), addPicture: async () => ({ failed: 0 }), pictures: async () => [], ...api });
	editing.start();
	editing.hear(demoPart({ tag: 'img', kind: 'image', src }));
	await vi.waitFor(() => expect(editing.look).not.toBeNull());
	await render(PictureField, { target, props: { editing } });
	return { editing, field: page.elementLocator(target) };
}

describe('PictureField', () => {
	it('makes a new picture from a few words and says how many are left', async () => {
		const makePicture = vi.fn(async () => ({ src: '/images/es-kopi.jpg' }));
		const { editing, field } = await draw({ shelf: async () => ({ available: true, left: 8 }), makePicture });
		await field.getByRole('button', { name: m.canvas_picture_new() }).click();
		await expect.element(field.getByText(m.canvas_picture_left({ count: '8' }))).toBeVisible();
		await field.getByLabelText(m.canvas_picture_new_label()).fill('Es kopi susu');
		await field.getByRole('button', { name: m.canvas_picture_make() }).click();
		await vi.waitFor(() => expect(editing.picture).toBe('/images/es-kopi.jpg'));
		expect(makePicture).toHaveBeenCalledWith({ shows: 'Es kopi susu', like: '/images/kopi.jpg', change: false });
	});

	it('only offers to change a picture that is in the app', async () => {
		const { field } = await draw({ shelf: async () => ({ available: true, left: 8 }) }, 'https://example.com/kopi.jpg');
		await expect.element(field.getByRole('button', { name: m.canvas_picture_new() })).toBeVisible();
		await expect.element(field.getByRole('button', { name: m.canvas_picture_change() })).not.toBeInTheDocument();
	});

	it('keeps the words when it did not work out', async () => {
		const { field } = await draw({ shelf: async () => ({ available: true, left: 8 }), makePicture: async () => ({ failed: NOT_MADE }) });
		await field.getByRole('button', { name: m.canvas_picture_change() }).click();
		await field.getByLabelText(m.canvas_picture_change_label()).fill('Lebih terang');
		await field.getByRole('button', { name: m.canvas_picture_make() }).click();
		await expect.element(field.getByRole('alert')).toHaveTextContent(m.canvas_picture_not_made());
		await field.getByRole('button', { name: m.canvas_picture_change() }).click();
		await expect.element(field.getByLabelText(m.canvas_picture_change_label())).toHaveValue('Lebih terang');
	});

	it('says so when the month is used up, and stays quiet where pictures cannot be made', async () => {
		const usedUp = await draw({ shelf: async () => ({ available: true, left: 0 }) });
		await expect.element(usedUp.field.getByText(m.canvas_picture_used_up())).toBeVisible();
		const off = await draw({ shelf: async () => ({ available: false, left: 0 }) });
		await expect.element(off.field.getByText(m.canvas_picture_upload())).toBeVisible();
		await expect.element(off.field.getByText(m.canvas_picture_used_up())).not.toBeInTheDocument();
	});
});
