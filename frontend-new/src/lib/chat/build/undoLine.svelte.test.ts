import { page } from 'vitest/browser';
import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import '$lib/ui/tokens.css';
import UndoLine from './UndoLine.svelte';
import type { Restored } from './undo';

async function draw(answer: Restored = 'done', props: Record<string, unknown> = {}, width = 440) {
	const target = document.createElement('div');
	target.setAttribute('data-nv-root', '');
	target.style.width = `${width}px`;
	document.body.append(target);
	const onrestore = vi.fn(async (_: number) => answer);
	const onhistory = vi.fn();
	await render(UndoLine, { target, props: { to: 11, busy: false, onrestore, onhistory, ...props } });
	return { onrestore, onhistory };
}

const back = () => page.getByRole('button', { name: 'Back to before this' });
const sure = () => page.getByRole('button', { name: 'Go back', exact: true });

describe('UndoLine', () => {
	it('says what happens to the data before it goes back', async () => {
		const { onrestore } = await draw();
		await back().click();
		expect(onrestore).not.toHaveBeenCalled();
		await expect.element(page.getByText('Your data stays as it is now.')).toBeVisible();
		await sure().click();
		expect(onrestore).toHaveBeenCalledExactlyOnceWith(11);
	});

	it('goes away again when the person changes their mind', async () => {
		const { onrestore } = await draw();
		await back().click();
		await page.getByRole('button', { name: 'Cancel' }).click();
		await expect.element(back()).toBeVisible();
		await expect.element(back()).toHaveFocus();
		expect(onrestore).not.toHaveBeenCalled();
	});

	it('is off during a build and says why', async () => {
		const { onrestore } = await draw('done', { busy: true });
		await expect.element(back()).toHaveAttribute('aria-disabled', 'true');
		await back().click({ force: true });
		await expect.element(page.getByText('You can do this once Koda is done.')).toBeVisible();
		await expect.element(sure()).not.toBeInTheDocument();
		expect(onrestore).not.toHaveBeenCalled();
	});

	it('says it when a build started in the meantime', async () => {
		await draw('building');
		await back().click();
		await sure().click();
		await expect.element(page.getByText('You can do this once Koda is done.')).toBeVisible();
		await expect.element(back()).toBeVisible();
	});

	it("a version without files says it can't be put back", async () => {
		await draw('no_files');
		await back().click();
		await sure().click();
		await expect.element(page.getByText("This version was made before Nomi kept its files, so it can't be put back.")).toBeVisible();
		await expect.element(back()).not.toBeInTheDocument();
	});

	it('can be tried again when it fails', async () => {
		await draw('failed');
		await back().click();
		await sure().click();
		await expect.element(page.getByText('Your app couldn’t go back yet. Try again.')).toBeVisible();
		await expect.element(sure()).toBeVisible();
	});

	it('leads to all versions', async () => {
		const { onhistory } = await draw();
		await back().click();
		await page.getByRole('button', { name: 'All versions' }).click();
		expect(onhistory).toHaveBeenCalledOnce();
	});

	it('stacks its choices on a narrow screen', async () => {
		await page.viewport(320, 640);
		await draw('done', {}, 288);
		await back().click();
		const boxes = [...document.querySelectorAll('[data-undo-choices] button')].map((one) => one.getBoundingClientRect());
		expect(boxes.length).toBe(3);
		for (const [index, box] of boxes.entries()) {
			expect(box.height).toBeGreaterThanOrEqual(44);
			expect(Math.round(box.width)).toBe(Math.round(boxes[0].width));
			if (index > 0) expect(box.top).toBeGreaterThanOrEqual(boxes[index - 1].bottom);
		}
		await page.viewport(1280, 800);
	});
});
