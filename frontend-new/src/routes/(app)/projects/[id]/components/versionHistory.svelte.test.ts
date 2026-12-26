import { page } from 'vitest/browser';
import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import '$lib/ui/tokens.css';
import type { Restored } from '$lib/chat/build/undo';
import type { AppVersion, VersionList } from '$lib/projects/versions';
import VersionHistory from './VersionHistory.svelte';

const made = (version: number, over: Partial<AppVersion> = {}): AppVersion => ({ version, by: { name: null, agent: 'Koda' }, at: '2026-12-25T07:02:00Z', summary: `Permintaan ${version}`, files: 20, restorable: true, restored_from: null, current: false, ...over });
const list = (versions: AppVersion[], has_more = false): VersionList => ({ versions, current: versions[0]?.version ?? 0, has_more });

async function draw(pages: (VersionList | null)[], answer: Restored = 'done', props: Record<string, unknown> = {}) {
	const target = document.createElement('div');
	target.setAttribute('data-nv-root', '');
	document.body.append(target);
	const load = vi.fn(async (_?: number) => pages.shift() ?? null);
	const onrestore = vi.fn(async (_: number) => answer);
	const onclose = vi.fn();
	await render(VersionHistory, { target, props: { open: true, load, busy: false, canChange: true, language: 'en', timeZone: 'Asia/Jakarta', onrestore, onclose, ...props } });
	return { load, onrestore, onclose };
}

describe('VersionHistory', () => {
	it('goes back to the version that was picked', async () => {
		const { onrestore, onclose } = await draw([list([made(12, { current: true }), made(11)])]);
		await expect.element(page.getByText('In use now')).toBeVisible();
		await expect.element(page.getByText('Your data stays as it is now.')).toBeVisible();
		await page.getByRole('button', { name: 'Use this version: Permintaan 11' }).click();
		expect(onrestore).toHaveBeenCalledExactlyOnceWith(11);
		await vi.waitFor(() => expect(onclose).toHaveBeenCalledOnce());
	});

	it('the one in use and one without files have no button', async () => {
		await draw([list([made(12, { current: true }), made(2, { restorable: false })])]);
		await expect.element(page.getByText("Can't be put back")).toBeVisible();
		expect(page.getByRole('button', { name: /Use this version/ }).elements()).toHaveLength(0);
	});

	it('shows older ones after the ones it has', async () => {
		const { load } = await draw([list([made(12, { current: true })], true), list([made(11)])]);
		await page.getByRole('button', { name: 'Show older versions' }).click();
		expect(load).toHaveBeenLastCalledWith(12);
		await expect.element(page.getByText('Permintaan 11')).toBeVisible();
		await expect.element(page.getByText('Permintaan 12')).toBeVisible();
		await expect.element(page.getByRole('button', { name: 'Show older versions' })).not.toBeInTheDocument();
	});

	it('stays open and says why when it can not go back', async () => {
		const { onclose } = await draw([list([made(12, { current: true }), made(11)])], 'building');
		await page.getByRole('button', { name: 'Use this version: Permintaan 11' }).click();
		await expect.element(page.getByText('You can do this once Koda is done.')).toBeVisible();
		expect(onclose).not.toHaveBeenCalled();
	});

	it('can be loaded again when that failed', async () => {
		await draw([null, list([made(1, { current: true })])]);
		await expect.element(page.getByText("The versions couldn't be loaded.")).toBeVisible();
		await page.getByRole('button', { name: 'Try again' }).click();
		await expect.element(page.getByText('Permintaan 1')).toBeVisible();
	});

	it('says so when there is nothing yet', async () => {
		await draw([list([])]);
		await expect.element(page.getByText('No versions yet.', { exact: false })).toBeVisible();
	});

	it('a viewer sees the list without buttons', async () => {
		await draw([list([made(12, { current: true }), made(11)])], 'done', { canChange: false });
		await expect.element(page.getByText('Permintaan 11')).toBeVisible();
		expect(page.getByRole('button', { name: /Use this version/ }).elements()).toHaveLength(0);
	});

	it('fits a very small phone', async () => {
		await page.viewport(320, 568);
		await draw([list([made(12, { current: true, summary: 'Tambah halaman laporan harian dengan total uang masuk per kasir dan unduh ke Excel' }), made(11)])]);
		const panel = page.getByRole('dialog').element();
		expect(panel.scrollWidth).toBeLessThanOrEqual(panel.clientWidth);
		expect(page.getByRole('button', { name: 'Use this version: Permintaan 11' }).element().getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
		await page.viewport(1280, 800);
	});
});
