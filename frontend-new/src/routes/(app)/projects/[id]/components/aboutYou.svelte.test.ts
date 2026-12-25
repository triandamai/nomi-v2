import { page } from 'vitest/browser';
import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import type { AboutSaved } from '$lib/onboarding/about';
import AboutYou from './AboutYou.svelte';

const unknown = { role: null, businessType: null, heardFrom: null };
const gratis: AboutSaved = { plan: { name: 'Gratis', left: 4 } };
const pick = (name: string) => page.getByRole('button', { name, exact: true }).click();

async function show(props: { known?: Record<string, string | null>; saved?: AboutSaved } = {}) {
	const save = vi.fn(async () => (props.saved === undefined ? gratis : props.saved));
	const onclose = vi.fn();
	const view = await render(AboutYou, { known: { ...unknown, ...props.known } as never, save, onclose });
	return { save, onclose, view };
}

const begin = () => pick('Answer');

describe('the short questions after the first version', () => {
	it('asks one at a time, keeps the answers, then shows the plan', async () => {
		const { save, onclose } = await show();

		await expect.element(page.getByText('3 short questions, so the crew can help you better.')).toBeVisible();
		await expect.element(page.getByRole('heading', { name: 'What do you do?' })).not.toBeInTheDocument();
		await begin();
		await expect.element(page.getByRole('heading', { name: 'What do you do?' })).toBeVisible();
		await pick('Business owner');
		await expect.element(page.getByText('2 of 3')).toBeVisible();
		await pick('Food and drink');
		await pick('TikTok');

		expect(save).toHaveBeenCalledExactlyOnceWith({ role: 'business_owner', businessType: 'food_beverage', heardFrom: 'tiktok' });
		await expect.element(page.getByText('Gratis plan: 4 builds left this month.')).toBeVisible();
		await expect.element(page.getByRole('link', { name: 'See plans' })).toHaveAttribute('href', '/settings/plan');
		await page.getByRole('button', { name: 'Close' }).click();
		expect(onclose).toHaveBeenCalledOnce();
	});

	it('asks only what we do not know yet', async () => {
		const { save } = await show({ known: { role: 'freelancer', heardFrom: 'google' } });

		await expect.element(page.getByText('One short question, so the crew can help you better.')).toBeVisible();
		await begin();
		await expect.element(page.getByRole('heading', { name: 'What kind of business is it?' })).toBeVisible();
		await expect.element(page.getByText('1 of 1')).not.toBeInTheDocument();
		await pick('Services');

		expect(save).toHaveBeenCalledExactlyOnceWith({ businessType: 'services' });
	});

	it('always lets you say later, and keeps what you already answered', async () => {
		const { save } = await show();

		await begin();
		await pick('Student');
		await pick('Later');

		expect(save).toHaveBeenCalledExactlyOnceWith({ role: 'student' });
	});

	it('goes away without a word about plans for someone who was invited', async () => {
		const { onclose } = await show({ saved: { plan: null } });

		await pick('Later');

		await vi.waitFor(() => expect(onclose).toHaveBeenCalledOnce());
	});

	it('says so when it was not saved, and tries again with the same answers', async () => {
		const { save } = await show({ saved: null });

		await pick('Later');
		await expect.element(page.getByText('Not saved yet.')).toBeVisible();
		save.mockResolvedValue(gratis);
		await pick('Try again');

		await expect.element(page.getByText('Gratis plan: 4 builds left this month.')).toBeVisible();
	});

	it('goes back to the answer before', async () => {
		await show();

		await begin();
		await pick('Student');
		await page.getByRole('button', { name: 'Previous question' }).click();

		await expect.element(page.getByRole('button', { name: 'Student', exact: true })).toHaveAttribute('aria-pressed', 'true');
	});
});
