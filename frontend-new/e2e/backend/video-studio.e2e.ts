import { expect, test } from '../support/test';
import { api, createAccount, signInAs } from './support/accounts';
import { seedDesignVersion } from './support/seed';

// Video Maker Studio against the real backend (Flow / Video Maker Studio — A video from Sora dVvzU,
// Screen / Watch it j2hkNi): a video project opens in its studio, the version's page plays on the
// backend's video runtime, the runtime reports the scene and the time, and picking a scene moves
// the video there with its notes.

const ROOT = `<!doctype html><html><head><meta name="viewport" content="width=640, height=360"><title>Promo</title>
<style>html, body { margin: 0; width: 640px; height: 360px; overflow: hidden; background: #000; }</style></head><body>
<div id="root" data-composition-id="main" data-start="0" data-width="640" data-height="360" data-duration="6" data-fps="30">
  <div id="intro" data-composition-id="intro" data-composition-src="compositions/intro.html" data-start="0" data-duration="2" data-notes="Steam rising off the kopi."></div>
  <div id="order" data-composition-id="order" data-name="Pre-order" data-composition-src="compositions/order.html" data-start="intro + 0" data-duration="4" data-notes="Close on the order link."></div>
</div></body></html>`;
const scene = (id: string, colour: string, words: string) =>
	`<template><style>#root { position: absolute; inset: 0; background: ${colour}; color: #fff; font: 600 40px sans-serif; }</style><div id="root" data-composition-id="${id}"><h1>${words}</h1></div></template>`;

test('a video opens in Video Maker Studio, plays, and moves to the scene picked', async ({ page, context }) => {
	await page.setViewportSize({ width: 1512, height: 862 });
	const account = await createAccount();
	await signInAs(context, account);
	const orgs = (await (await api(account, '/api/orgs')).json()) as { orgs: { id: string }[]; project_org_id: string | null };
	const made = (await (await api(account, '/api/projects', { method: 'POST', body: JSON.stringify({ org_id: orgs.project_org_id ?? orgs.orgs[0].id, kind: 'video' }) })).json()) as { project_id: string; session_id: string };
	await seedDesignVersion(made.session_id, account.email, {
		kind: 'video',
		title: '12-second promo',
		files: [
			{ path: 'index.html', type: 'text/html; charset=utf-8', content: ROOT },
			{ path: 'compositions/intro.html', type: 'text/html; charset=utf-8', content: scene('intro', '#b3261e', 'Es Kopi Cekek') },
			{ path: 'compositions/order.html', type: 'text/html; charset=utf-8', content: scene('order', '#1f4e8c', 'Order ahead') },
		],
	});

	await page.goto(`/projects/${made.project_id}`);
	await expect(page.getByRole('heading', { name: 'New project' })).toBeVisible();
	await expect(page.getByText('2 scenes · 0:06 · version 1')).toBeVisible();
	const scenes = page.getByRole('navigation', { name: 'Scenes' });
	await expect(scenes.getByRole('button', { name: 'Scene 1: Intro, at 00:00, 2s' })).toBeVisible();
	await expect(scenes.getByRole('button', { name: 'Scene 2: Pre-order, at 00:02, 4s' })).toBeVisible();
	await expect(page.getByRole('button', { name: 'Export MP4' })).toBeVisible();
	await expect(page.getByRole('button', { name: 'Approve v1' })).toBeVisible();
	await expect(page.getByText('360p · 30 fps')).toBeVisible();

	// The runtime mounts the scenes in the sandboxed frame and plays; the Studio pauses it and picks.
	const video = page.frameLocator('iframe[title="Video: New project"]');
	await expect(page.getByRole('slider', { name: 'Position in the video' })).not.toHaveValue('0');
	await page.getByRole('button', { name: 'Pause' }).click();
	await expect(page.getByRole('button', { name: 'Play', exact: true })).toBeVisible();

	await scenes.getByRole('button', { name: 'Scene 1: Intro, at 00:00, 2s' }).click();
	await expect(scenes.getByRole('button', { name: 'Scene 1: Intro, at 00:00, 2s' })).toHaveAttribute('aria-current', 'true');
	await expect(page.getByRole('region', { name: 'Scene 1 · Intro · 2s' })).toContainText('Steam rising off the kopi.');
	await expect(video.getByRole('heading', { name: 'Es Kopi Cekek' })).toBeVisible();
	await expect(video.getByRole('heading', { name: 'Order ahead' })).toBeHidden();

	await scenes.getByRole('button', { name: 'Scene 2: Pre-order, at 00:02, 4s' }).click();
	await expect(scenes.getByRole('button', { name: 'Scene 2: Pre-order, at 00:02, 4s' })).toHaveAttribute('aria-current', 'true');
	await expect(page.getByRole('region', { name: 'Scene 2 · Pre-order · 4s' })).toContainText('Close on the order link.');
	await expect(video.getByRole('heading', { name: 'Order ahead' })).toBeVisible();
	await expect(video.getByRole('heading', { name: 'Es Kopi Cekek' })).toBeHidden();
	await expect(page.getByText('00:02 / 00:06')).toBeVisible();

	await page.getByRole('button', { name: 'Play from the start' }).click();
	await expect(page.getByRole('button', { name: 'Pause' })).toBeVisible();
});

test('a video Sora hasn’t saved yet waits in Video Maker Studio', async ({ page, context }) => {
	await page.setViewportSize({ width: 1512, height: 862 });
	const account = await createAccount();
	await signInAs(context, account);
	const orgs = (await (await api(account, '/api/orgs')).json()) as { orgs: { id: string }[]; project_org_id: string | null };
	const made = (await (await api(account, '/api/projects', { method: 'POST', body: JSON.stringify({ org_id: orgs.project_org_id ?? orgs.orgs[0].id, kind: 'video' }) })).json()) as { project_id: string };
	await page.goto(`/projects/${made.project_id}`);
	await expect(page.getByText('Sora is making the video', { exact: true })).toBeVisible();
	await expect(page.getByRole('status').getByText('No video yet')).toBeVisible();
	await expect(page.getByRole('complementary', { name: 'Sora' })).toBeVisible();
});

test.describe('on a phone (Flow / Mobile Video Maker Studio skj4u, Screen / Watch it vTVlA)', () => {
	test.use({ viewport: { width: 390, height: 844 }, userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1', hasTouch: true });

	test('a video is the pen’s phone screen: back, title, the video, controls, scenes, notes, actions, and Sora’s ask bar', async ({ page, context }) => {
		const account = await createAccount();
		await signInAs(context, account);
		const orgs = (await (await api(account, '/api/orgs')).json()) as { orgs: { id: string }[]; project_org_id: string | null };
		const made = (await (await api(account, '/api/projects', { method: 'POST', body: JSON.stringify({ org_id: orgs.project_org_id ?? orgs.orgs[0].id, kind: 'video' }) })).json()) as { project_id: string; session_id: string };
		await seedDesignVersion(made.session_id, account.email, {
			kind: 'video',
			title: '12-second promo',
			files: [
				{ path: 'index.html', type: 'text/html; charset=utf-8', content: ROOT },
				{ path: 'compositions/intro.html', type: 'text/html; charset=utf-8', content: scene('intro', '#b3261e', 'Es Kopi Cekek') },
				{ path: 'compositions/order.html', type: 'text/html; charset=utf-8', content: scene('order', '#1f4e8c', 'Order ahead') },
			],
		});
		await page.goto(`/projects/${made.project_id}`, { waitUntil: 'networkidle' });

		await expect(page.getByRole('navigation', { name: 'Main' })).toHaveCount(0);
		await expect(page.getByRole('link', { name: 'Projects' })).toHaveAttribute('href', '/projects');
		await expect(page.getByRole('heading', { level: 1, name: 'New project' })).toBeVisible();
		await expect(page.getByText('2 scenes · 0:06 · version 1')).toBeVisible();
		await expect(page.getByRole('complementary', { name: 'Sora' })).toHaveCount(0);

		const box = (await page.locator('iframe[title="Video: New project"]').boundingBox())!;
		expect(Math.round(box.x)).toBe(16);
		expect(Math.round(box.width)).toBe(358);
		expect(Math.round(box.height)).toBe(201);

		const scenes = page.getByRole('navigation', { name: 'Scenes' });
		await page.getByRole('button', { name: 'Pause' }).click();
		await scenes.getByRole('button', { name: 'Scene 2: Pre-order, at 00:02, 4s' }).click();
		await expect(page.getByRole('region', { name: 'Scene 2 · Pre-order · 4s' })).toContainText('Close on the order link.');
		await expect(page.getByRole('button', { name: 'Export MP4' })).toBeVisible();
		await page.getByRole('button', { name: 'Approve', exact: true }).click();
		await expect(page.getByRole('button', { name: 'Approved' })).toBeDisabled();

		await page.getByRole('button', { name: 'Ask Sora for a change…' }).click();
		await expect(page.getByRole('textbox', { name: 'Message' })).toBeVisible();
		await page.getByRole('button', { name: 'Back' }).click();
		await expect(page.getByText('2 scenes · 0:06 · version 1')).toBeVisible();
	});
});
