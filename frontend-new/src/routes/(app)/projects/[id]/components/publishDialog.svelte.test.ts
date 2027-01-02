import { page } from 'vitest/browser';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import '$lib/ui/tokens.css';
import type { PublishAnswer, PublishCheck } from '$lib/projects/publishCheck';
import PublishDialog from './PublishDialog.svelte';

const safe: PublishCheck = {
	ready: true,
	items: [
		{ id: 'tables_locked', ok: true, detail: null },
		{ id: 'no_secret_in_code', ok: true, detail: null },
	],
	data: {
		first_publish: true,
		tables: [
			{ name: 'category', rows: 3, suggested: true, cannot: null, needs: [] },
			{ name: 'orders', rows: 2, suggested: false, cannot: null, needs: [] },
			{ name: 'product', rows: 1240, suggested: true, cannot: null, needs: ['category'] },
			{ name: 'staff_shift', rows: 4, suggested: false, cannot: 'accounts', needs: [] },
		],
	},
};
const open: PublishCheck = { ...safe, ready: false, items: [{ id: 'tables_locked', ok: false, detail: 'Anyone can read the orders table\nAnyone can change the product table' }, safe.items[1]] };
const later: PublishCheck = { ...safe, data: { first_publish: false, tables: [] } };

async function draw(props: Record<string, unknown> = {}, checks: (PublishCheck | null)[] = [safe], answer: PublishAnswer = { started: true }) {
	const target = document.createElement('div');
	target.setAttribute('data-nv-root', '');
	document.body.append(target);
	const load = vi.fn(async () => (checks.length > 1 ? checks.shift()! : checks[0]));
	const publish = vi.fn(async (_: string[]) => answer);
	const onclose = vi.fn();
	await render(PublishDialog, { target, props: { open: true, name: 'Kasir Kopi Senja', address: null, newAddress: 'a new address on apps.nomi.build', lastFailed: false, load, publish, running: null, stopping: false, onstop: vi.fn(), language: 'en', onclose, ...props } });
	return { target, load, publish, onclose };
}

const button = (name: string) => page.getByRole('button', { name, exact: true });
const tick = (name: RegExp) => page.getByRole('checkbox', { name });

describe('PublishDialog', () => {
	afterEach(() => vi.restoreAllMocks());

	it('lists the steps in plain words, with the one it is at', async () => {
		await page.viewport(320, 720);
		const { target } = await draw({ running: { elapsed: '1:35', step: 'build' } });
		await expect.element(page.getByText('Preparing database')).toBeVisible();
		expect(target.querySelector('[data-status="current"]')?.textContent).toContain('Building your app');
		const panel = target.querySelector<HTMLElement>('.nv-dlg-panel')!;
		expect(panel.scrollWidth).toBeLessThanOrEqual(panel.clientWidth);
	});

	it('says what it waits for while the publish is prepared, with nothing to stop yet', async () => {
		await page.viewport(320, 720);
		const { target, onclose } = await draw({ running: { elapsed: '1:35', preparing: true } });
		await expect.element(page.getByText('Getting its data and backend ready first.', { exact: false })).toBeInTheDocument();
		await expect.element(page.getByText('1:35')).toBeInTheDocument();
		expect(button('Stop').query()).toBeNull();
		const panel = target.querySelector<HTMLElement>('.nv-dlg-panel')!;
		expect(panel.scrollWidth).toBeLessThanOrEqual(panel.clientWidth);
		const close = target.querySelector<HTMLElement>('.nv-dlg-foot button')!;
		expect(close.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
		close.click();
		expect(onclose).toHaveBeenCalledOnce();
	});

	it('the button waits for the check', async () => {
		let answered: (check: PublishCheck) => void = () => {};
		const { publish } = await draw({ load: () => new Promise<PublishCheck>((done) => (answered = done)) });
		await expect.element(button('Publish')).toBeDisabled();
		await expect.element(page.getByRole('status', { name: 'Checking your app' })).toBeInTheDocument();
		answered(safe);
		await expect.element(button('Publish')).toBeEnabled();
		await expect.element(button('Publish')).toHaveAttribute('data-variant', 'primary');
		await button('Publish').click();
		expect(publish).toHaveBeenCalledExactlyOnceWith(['category', 'product']);
	});

	it('orders are never ticked by themselves', async () => {
		const { publish } = await draw();
		await expect.element(tick(/^product/)).toBeChecked();
		await expect.element(tick(/^orders/)).not.toBeChecked();
		await expect.element(tick(/^staff shift/)).toBeDisabled();
		await expect.element(page.getByText('1,240 rows')).toBeVisible();
		await expect.element(page.getByText('Tied to test accounts')).toBeVisible();
		await page.getByText('orders', { exact: true }).click();
		await button('Publish').click();
		expect(publish).toHaveBeenCalledExactlyOnceWith(['category', 'orders', 'product']);
	});

	it('says how many pictures are still examples, and stays quiet when none are', async () => {
		await draw({}, [{ ...safe, example_pictures: 3 }]);
		await expect.element(page.getByText('3 pictures are still examples made by Nomi')).toBeVisible();
		await expect.element(button('Publish')).toBeEnabled();
		document.body.replaceChildren();
		await draw({}, [{ ...safe, example_pictures: 0 }]);
		await expect.element(button('Publish')).toBeEnabled();
		await expect.element(page.getByText(/still examples/)).not.toBeInTheDocument();
	});

	it('what a table needs is ticked and unticked with it', async () => {
		await draw();
		await page.getByText('category', { exact: true }).click();
		await expect.element(tick(/^product/)).not.toBeChecked();
		await page.getByText('product', { exact: true }).click();
		await expect.element(tick(/^category/)).toBeChecked();
	});

	it('what isn’t safe goes to Koda, and there is no way around it', async () => {
		const { publish, target, onclose } = await draw({}, [open], { notSafe: open, fixing: true });
		await expect.element(page.getByText('Anyone can read the orders table')).toBeVisible();
		await expect.element(page.getByText('Anyone can change the product table')).toBeVisible();
		await expect.element(button('Publish')).not.toBeInTheDocument();
		expect([...target.querySelectorAll('.nv-dlg-foot button')]).toHaveLength(1);
		await button('Koda fixes it first').click();
		expect(publish).toHaveBeenCalledExactlyOnceWith([]);
		await expect.element(page.getByText(/Koda is fixing it/)).toBeVisible();
		await button('See it in the chat').click();
		expect(onclose).toHaveBeenCalledOnce();
	});

	it('something that turned unsafe meanwhile stops it too', async () => {
		await draw({}, [safe], { notSafe: open, fixing: false });
		await button('Publish').click();
		await expect.element(page.getByText('Anyone can read the orders table')).toBeVisible();
		await expect.element(page.getByText(/Koda couldn’t start on it/)).toBeVisible();
		await expect.element(button('Koda fixes it first')).toBeEnabled();
	});

	it('a failed publish says the old version is still online', async () => {
		const { target } = await draw({ address: 'kasir.apps.nomi.build', lastFailed: true }, [later]);
		await expect.element(page.getByText('The last publish failed. The old version is still online.')).toBeVisible();
		await expect.element(page.getByText('kasir.apps.nomi.build')).toBeVisible();
		await expect.element(page.getByText('Your customers’ data doesn’t change')).toBeVisible();
		expect(target.querySelectorAll('input[type=checkbox]')).toHaveLength(0);
	});

	it('a first publish that failed doesn’t claim anything is online', async () => {
		await draw({ lastFailed: true });
		await expect.element(page.getByText('The last publish failed. Nothing is online yet.')).toBeVisible();
	});

	it('a check that didn’t work can be run again', async () => {
		const { load, publish } = await draw({}, [null, safe]);
		await expect.element(page.getByText(/couldn’t be checked/)).toBeVisible();
		await button('Check again').click();
		await expect.element(button('Publish')).toBeEnabled();
		expect(load).toHaveBeenCalledTimes(2);
		expect(publish).not.toHaveBeenCalled();
	});

	it('a publish that is refused says why and stays open', async () => {
		const { onclose } = await draw({}, [later], { refused: 'There is nothing to publish yet' });
		await button('Publish').click();
		await expect.element(page.getByRole('alert')).toHaveTextContent('There is nothing to publish yet');
		await expect.element(button('Publish')).toBeEnabled();
		expect(onclose).not.toHaveBeenCalled();
	});

	it('an older project has nothing to check', async () => {
		const { target } = await draw({}, [{ ...later, items: [] }]);
		await expect.element(button('Publish')).toBeEnabled();
		expect(target.textContent).not.toContain('Safety check');
	});

	it('while it runs it can be stopped', async () => {
		const onstop = vi.fn();
		const { load } = await draw({ running: { elapsed: '0:14' }, onstop });
		await expect.element(page.getByText('0:14')).toBeVisible();
		await button('Stop').click();
		expect(onstop).toHaveBeenCalledOnce();
		expect(load).not.toHaveBeenCalled();
	});

	it.each([390, 320])('fits a phone %i wide, every row easy to tap', async (width) => {
		await page.viewport(width, 720);
		const { target } = await draw();
		await expect.element(button('Publish')).toBeEnabled();
		const panel = target.querySelector<HTMLElement>('.nv-dlg-panel')!;
		expect(panel.scrollWidth).toBeLessThanOrEqual(panel.clientWidth);
		for (const row of target.querySelectorAll<HTMLElement>('.pd-table, .nv-dlg-foot button')) expect(row.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
		const [foot, only] = [target.querySelector('.pd-foot')!, target.querySelector('.nv-dlg-foot button')!].map((one) => one.getBoundingClientRect().width);
		expect(only).toBeCloseTo(foot, 0);
	});
});
