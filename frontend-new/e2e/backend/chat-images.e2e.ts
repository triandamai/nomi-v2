import { expect, test } from '@playwright/test';
import { api, createAccount, signInAs } from './support/accounts';
import { seedDesignImage, seedReply } from './support/seed';

// Images Sora made in a chat (Sora Studio → App / Chat / Image block jw2h0, Phone / Chat / Image
// block OSklv), against the real backend: each image is posted as Sora's turn posts it (one message
// with its image block, the picture kept under the chat), then what Sora says about them. The chat
// shows them under that text as one grid with what made them; they open large and download.

async function chatWithImages() {
	const account = await createAccount();
	const { session_id } = (await (await api(account, '/api/sessions', { method: 'POST' })).json()) as { session_id: string };
	const files: string[] = [];
	for (const aspect of ['4:5', '1:1']) {
		const file = await seedDesignImage(session_id);
		files.push(file);
		await seedReply(session_id, { content: `An image (${aspect})`, agent: 'Sora', blocks: [{ kind: 'image', url: `/design-images/${session_id}/${file}`, aspect, size: '1K', model: 'gemini-nano-banana-2.1', usd: 0.0336 }] });
	}
	await seedReply(session_id, { content: 'Here are two for the menu.', agent: 'Sora', blocks: [] });
	return { account, sessionId: session_id, files };
}

test('the images Sora made sit under what she says, open large and download', async ({ context, page }) => {
	const { account, sessionId, files } = await chatWithImages();
	await signInAs(context, account);
	await page.goto(`/chat/${sessionId}`, { waitUntil: 'networkidle' });

	await expect(page.getByText('Here are two for the menu.')).toBeVisible();
	await expect(page.getByText('An image (4:5)')).toHaveCount(0);
	await expect(page.getByText('2 images', { exact: true })).toBeVisible();
	const second = page.getByRole('img', { name: 'Image 2 of 2' });
	await expect(second).toBeVisible();
	await expect.poll(() => second.evaluate((image: HTMLImageElement) => image.naturalWidth)).toBe(2);

	const download = page.getByRole('link', { name: 'Download image 2' });
	await expect(download).toHaveAttribute('href', `/design-images/${sessionId}/${files[1]}?download`);
	const saved = await page.request.get(`/design-images/${sessionId}/${files[1]}?download`);
	expect(saved.headers()['content-disposition']).toBe(`attachment; filename="${files[1]}"`);
	expect(saved.headers()['content-type']).toBe('image/png');

	await second.hover();
	await page.getByRole('button', { name: 'Open image 2' }).click();
	const viewer = page.getByRole('dialog');
	await expect(viewer.getByText('Image 2 of 2')).toBeVisible();
	await expect(viewer.getByText('Made by Sora')).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(viewer).toHaveCount(0);
});

test('someone who can’t open the chat can’t see its images', async ({ browser }) => {
	const { sessionId, files } = await chatWithImages();
	const stranger = await createAccount();
	const context = await browser.newContext();
	await signInAs(context, stranger);
	const response = await context.request.get(`/design-images/${sessionId}/${files[0]}`);
	expect(response.status()).toBe(404);
	await context.close();
});

test.describe('on a phone', () => {
	test.use({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });

	test('the first image takes the width, and a tap opens it large', async ({ context, page }) => {
		const { account, sessionId } = await chatWithImages();
		await signInAs(context, account);
		await page.goto(`/chat/${sessionId}`, { waitUntil: 'networkidle' });
		const first = page.getByRole('button', { name: 'Open image 1' });
		await expect(first).toBeVisible();
		expect((await first.boundingBox())?.height).toBe(200);
		await first.tap();
		await expect(page.getByRole('dialog').getByText('Image 1 of 2')).toBeVisible();
	});
});
