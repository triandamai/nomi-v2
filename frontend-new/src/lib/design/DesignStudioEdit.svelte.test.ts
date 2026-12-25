import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import '$lib/ui/tokens.css';
import DesignStudio from './DesignStudio.svelte';
import type { StudioPreview } from './designStudio';

vi.mock('$lib/design/studioFonts', () => ({ loadStudioFonts: vi.fn(async () => true) }));

const board = (words: string) =>
	JSON.stringify({
		version: '1.0',
		variables: { 'color-ink': { type: 'color', value: '#1C1917' }, 'color-accent': { type: 'color', value: '#B45309' } },
		children: [{ id: 'home', type: 'frame', name: 'Beranda', width: 640, height: 400, children: [{ id: 'title', type: 'text', content: words, width: 640, height: 400, textGrowth: 'fixed-width-height', fontSize: 80, fill: '$color-ink' }] }],
	});
const version = (number: number): StudioPreview => ({
	version: number,
	direction_id: 'warm-roastery',
	title: 'Kopi Senja',
	pages: [{ path: 'home', title: 'Beranda' }],
	elements: [{ id: 'title', kind: 'element', label: 'title', pages: ['home'] }],
	preview_token: String(number).repeat(64),
	published_url: null,
	pen_files: ['canvas.pen'],
	created_at: '2026-12-25T06:00:00Z',
});
const json = (body: object, status = 200) => new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });

function mountRoot() {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	host.setAttribute('data-theme', 'light');
	host.style.cssText = 'width:100vw;height:100vh';
	document.body.innerHTML = '';
	document.body.style.margin = '0';
	document.body.append(host);
	return host;
}

describe("changing Sora's board by hand", () => {
	const fetchSpy = vi.fn<(input: RequestInfo | URL, init?: RequestInit) => Promise<Response>>();
	const onrefresh = vi.fn(async () => {});
	let sessionId = '';
	let count = 0;
	const answerWith = (answers: Record<string, () => Response>) =>
		fetchSpy.mockImplementation(async (input) => {
			const url = String(input);
			if (url.endsWith('/canvas.pen')) return new Response(board(url.includes('4444') ? 'Kopi Dago' : 'Kopi Senja'));
			return Object.entries(answers).find(([path]) => url.endsWith(path))?.[1]() ?? new Response('', { status: 404 });
		});
	const bodyOf = (path: string) => JSON.parse(String(fetchSpy.mock.calls.find(([input]) => String(input).endsWith(path))?.[1]?.body));
	const open = (props: object = {}) =>
		render(DesignStudio, { target: mountRoot(), props: { sessionId, directions: null, previews: [version(3)], feedback: [], approval: null, onrefresh, ...props } });
	const clickBoard = async () => {
		const canvas = await vi.waitFor(() => {
			const found = document.querySelector<HTMLCanvasElement>('.ds-stage canvas');
			if (!found || found.clientWidth === 0) throw new Error('no board yet');
			return found;
		});
		await userEvent.click(canvas, { position: { x: canvas.clientWidth / 2, y: canvas.clientHeight / 2 } });
	};

	beforeEach(async () => {
		sessionId = `s-edit-${++count}`;
		onrefresh.mockClear();
		fetchSpy.mockReset();
		vi.stubGlobal('fetch', fetchSpy);
		await page.viewport(1280, 800);
	});
	afterEach(() => vi.unstubAllGlobals());

	it('changes words and a colour, takes one back, and saves the rest as one version', async () => {
		answerWith({ '/design/edit': () => json({ version: 4 }, 201) });
		const { rerender } = await open();
		await page.getByRole('button', { name: 'Edit (E)' }).click();
		await expect.element(page.getByText('Click any words or part of the design to change it.')).toBeVisible();
		await clickBoard();
		const words = page.getByRole('textbox', { name: 'Text' });
		await expect.element(words).toHaveValue('Kopi Senja');
		await words.fill('Kopi Dago');
		await expect.element(page.getByText('1 change', { exact: true })).toBeVisible();
		await page.getByRole('button', { name: 'Main colour' }).click();
		await expect.element(page.getByText('2 changes', { exact: true })).toBeVisible();
		await page.getByRole('button', { name: 'Undo' }).click();
		await expect.element(page.getByText('1 change', { exact: true })).toBeVisible();
		await page.getByRole('button', { name: 'Save', exact: true }).click();

		await vi.waitFor(() => expect(onrefresh).toHaveBeenCalledTimes(1));
		expect(bodyOf('/design/edit')).toEqual({ version: 3, edits: [{ screen: 'home', part: 'title', text: 'Kopi Dago' }] });
		await expect.element(page.getByText('Saved as version 4')).toBeVisible();
		await expect.element(page.getByText('1 change', { exact: true })).not.toBeInTheDocument();
		await rerender({ previews: [version(3), version(4)] });
		await expect.element(words).toHaveValue('Kopi Dago');
	});

	it("keeps the board the person is changing when Sora saves a newer one, and puts the change on hers", async () => {
		answerWith({ '/design/edit': () => json({ version: 5 }, 201) });
		const { rerender } = await open();
		await page.getByRole('button', { name: 'Edit (E)' }).click();
		await clickBoard();
		await page.getByRole('textbox', { name: 'Text' }).fill('Kopi Lembang');
		await rerender({ previews: [version(3), version(4)] });
		await expect.element(page.getByRole('textbox', { name: 'Text' })).toHaveValue('Kopi Lembang');
		await page.getByRole('button', { name: 'Save', exact: true }).click();
		await vi.waitFor(() => expect(bodyOf('/design/edit').version).toBe(4));
	});

	it('is still there after looking somewhere else, and says so when it could not be saved', async () => {
		answerWith({ '/design/edit': () => json({ message: 'gone' }, 409) });
		const first = await open();
		await page.getByRole('button', { name: 'Edit (E)' }).click();
		await clickBoard();
		await page.getByRole('textbox', { name: 'Text' }).fill('Kopi Dago');
		await first.unmount();
		await open();
		await expect.element(page.getByText('1 change', { exact: true })).toBeVisible();
		await page.getByRole('button', { name: 'Save', exact: true }).click();
		await expect.element(page.getByRole('alert')).toHaveTextContent('This just changed. Open the newest version, then try again.');
		await page.getByRole('button', { name: 'Discard' }).click();
		await expect.element(page.getByText('1 change', { exact: true })).not.toBeInTheDocument();
	});

	it('hands Koda the version with the changes in it', async () => {
		answerWith({ '/design/edit': () => json({ version: 4 }, 201), '/select-and-build': () => json({ message: 'busy' }, 423) });
		await open({ appExists: true });
		await page.getByRole('button', { name: 'Edit (E)' }).click();
		await clickBoard();
		await page.getByRole('textbox', { name: 'Text' }).fill('Kopi Dago');
		await page.getByRole('button', { name: 'Use this look' }).click();
		await page.getByRole('dialog').getByRole('button', { name: 'Use this look' }).click();
		await vi.waitFor(() => expect(bodyOf('/select-and-build')).toEqual({ version: 4, direction_id: 'warm-roastery' }));
		expect(bodyOf('/design/edit').version).toBe(3);
	});

	it.each([
		[390, 844],
		[320, 568],
	])('fits a %ix%i phone with the fields under the board', async (width, height) => {
		await page.viewport(width, height);
		answerWith({});
		await open({ embedded: true });
		await page.getByRole('button', { name: 'Edit (E)' }).click();
		await clickBoard();
		const words = page.getByRole('textbox', { name: 'Text' });
		await words.fill('Kopi Dago');
		await expect.element(page.getByRole('button', { name: 'Save', exact: true })).toBeVisible();
		const canvas = document.querySelector('.ds-stage canvas')!.getBoundingClientRect();
		const field = words.element().getBoundingClientRect();
		expect(field.top).toBeGreaterThan(canvas.bottom - 1);
		expect(canvas.height).toBeGreaterThan(height * 0.3);
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(width);
	});
});

describe('using a look on an app that exists', () => {
	const fetchSpy = vi.fn<(input: RequestInfo | URL, init?: RequestInit) => Promise<Response>>();
	afterEach(() => vi.unstubAllGlobals());

	it('says what changes and what stays, then hands it to Koda', async () => {
		await page.viewport(1280, 800);
		let busy = true;
		fetchSpy.mockImplementation(async (input) => {
			const url = String(input);
			if (url.endsWith('/canvas.pen')) return new Response(board('Kopi Senja'));
			if (!url.endsWith('/select-and-build')) return new Response('', { status: 404 });
			if (busy) return json({ message: 'Koda is still working in this chat' }, 423);
			return json({ approval: { version: 3, note: null, created_at: '2026-12-25T06:00:00Z' }, handoff_version: 1, direction_id: 'warm-roastery', delegated_to: 'coding', project_id: 'p1' }, 201);
		});
		vi.stubGlobal('fetch', fetchSpy);
		render(DesignStudio, { target: mountRoot(), props: { sessionId: 's-look', directions: null, previews: [version(3)], feedback: [], approval: null, appExists: true } });

		await page.getByRole('button', { name: 'Use this look' }).click();
		const dialog = page.getByRole('dialog', { name: 'Use this look for your app?' });
		await expect.element(dialog.getByText(/Your pages and data stay as they are/)).toBeVisible();
		await dialog.getByRole('button', { name: 'Use this look' }).click();
		await expect.element(dialog.getByText("Koda is still working on something. Try again when that's done.")).toBeVisible();
		busy = false;
		await dialog.getByRole('button', { name: 'Use this look' }).click();
		await expect.element(page.getByText('Koda is putting this look on your app').first()).toBeVisible();
		expect(JSON.parse(String(fetchSpy.mock.calls.at(-1)?.[1]?.body))).toEqual({ version: 3, direction_id: 'warm-roastery' });
	});
});
