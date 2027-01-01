import { tick } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';
import { PreviewFrames } from '$lib/projects/previewFrames.svelte';
import { m } from '$lib/paraglide/messages';
import PreviewStage, { type PreviewLive } from './PreviewStage.svelte';

const hosts: HTMLElement[] = [];

function inRoot(width = 1280, height = 800, theme: 'dark' | 'light' = 'dark'): HTMLElement {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	host.setAttribute('data-theme', theme);
	host.style.width = `${width}px`;
	host.style.height = `${height}px`;
	host.style.display = 'flex';
	host.style.flexDirection = 'column';
	document.body.append(host);
	hosts.push(host);
	return host;
}

afterEach(() => {
	while (hosts.length) hosts.pop()?.remove();
	vi.restoreAllMocks();
});

describe('PreviewStage polish & device frames', () => {
	it('renders subtle dot-grid canvas with data-nv-dot-canvas in both dark and light modes', async () => {
		await page.viewport(1280, 800);
		for (const theme of ['dark', 'light'] as const) {
			const host = inRoot(840, 680, theme);
			await render(PreviewStage, {
				target: host,
				props: {
					title: 'Warung Kopi Menu',
					frameUrl: 'about:blank',
					showDeviceSwitch: true,
				},
			});

			const stage = host.querySelector('[data-nv-dot-canvas]') as HTMLElement | null;
			expect(stage).not.toBeNull();
			const style = getComputedStyle(stage as HTMLElement);
			expect(style.backgroundImage).toContain('radial-gradient');
			expect(style.backgroundSize).toBe('20px 20px');
			host.remove();
		}
	});

	it('replaces legacy project files copy with concise index.html or Local preview', async () => {
		await page.viewport(1280, 800);
		const cases = [
			{ props: { title: 'App A', frameUrl: 'about:blank' }, expected: 'index.html' },
			{ props: { title: 'App B', frameUrl: 'about:blank', shownUrl: "the project's files" }, expected: 'index.html' },
			{ props: { title: 'App C', frameUrl: 'about:blank', shownUrl: 'the project’s files' }, expected: 'index.html' },
			{ props: { title: 'App D', frameUrl: 'about:blank', shownUrl: 'file proyek' }, expected: 'index.html' },
			{ props: { title: 'App E', frameUrl: 'about:blank', sandboxOn: true, sandboxPhase: 'running' as const }, expected: 'Local preview' },
			{ props: { title: 'App F', frameUrl: 'about:blank', shownUrl: 'warung.nomi.app' }, expected: 'warung.nomi.app' },
		];

		for (const testCase of cases) {
			const host = inRoot(840, 680, 'dark');
			await render(PreviewStage, {
				target: host,
				props: testCase.props,
			});

			expect(host.textContent).not.toMatch(/the project['’]s files/i);
			expect(host.textContent).toContain(testCase.expected);
			host.remove();
		}
	});

	it('supports Desktop, Tablet, and Phone device frames with keyboard navigation and dark-mode non-white single-border bezels', async () => {
		await page.viewport(1280, 800);
		const onDeviceChange = vi.fn();
		const host = inRoot(920, 760, 'dark');
		await render(PreviewStage, {
			target: host,
			props: {
				title: 'Warung Kopi Menu',
				frameUrl: 'about:blank',
				showDeviceSwitch: true,
				onDeviceChange,
			},
		});

		const desktopRadio = page.getByRole('radio', { name: 'Desktop' });
		const tabletRadio = page.getByRole('radio', { name: 'Tablet' });
		const phoneRadio = page.getByRole('radio', { name: 'Phone' });

		await expect.element(desktopRadio).toHaveAttribute('aria-checked', 'true');
		const deskFrame = host.querySelector('[data-device-frame="desktop"]') as HTMLElement | null;
		expect(deskFrame).not.toBeNull();
		const deskStyle = getComputedStyle(deskFrame as HTMLElement);
		expect(deskStyle.backgroundColor).not.toBe('rgb(255, 255, 255)');
		expect(deskStyle.outlineStyle).toBe('none');

		await userEvent.click(tabletRadio);
		await tick();
		await expect.element(tabletRadio).toHaveAttribute('aria-checked', 'true');
		const tabletFrame = host.querySelector('[data-device-frame="tablet"]') as HTMLElement | null;
		expect(tabletFrame).not.toBeNull();
		const tabletStyle = getComputedStyle(tabletFrame as HTMLElement);
		expect(tabletStyle.backgroundColor).not.toBe('rgb(255, 255, 255)');
		expect(tabletStyle.outlineStyle).toBe('none');
		const tabletNotch = host.querySelector('[data-device-notch]') as HTMLElement | null;
		if (tabletNotch) {
			expect(getComputedStyle(tabletNotch).borderBottomWidth).toBe('0px');
		}

		await userEvent.click(phoneRadio);
		await tick();
		await expect.element(phoneRadio).toHaveAttribute('aria-checked', 'true');
		expect(onDeviceChange).toHaveBeenLastCalledWith('phone');
		const phoneFrame = host.querySelector('[data-phone-frame]') as HTMLElement | null;
		expect(phoneFrame).not.toBeNull();
		expect(phoneFrame?.getAttribute('data-device-frame')).toBe('phone');
		const phoneStyle = getComputedStyle(phoneFrame as HTMLElement);
		expect(phoneStyle.backgroundColor).not.toBe('rgb(255, 255, 255)');
		expect(phoneStyle.outlineStyle).toBe('none');
		expect(parseFloat(phoneStyle.borderTopWidth)).toBeLessThanOrEqual(2);
		const phoneNotch = host.querySelector('[data-device-notch]') as HTMLElement | null;
		if (phoneNotch) {
			expect(getComputedStyle(phoneNotch).borderBottomWidth).toBe('0px');
		}

		(desktopRadio.element() as HTMLElement).focus();
		await userEvent.keyboard('{ArrowRight}');
		await expect.element(tabletRadio).toHaveAttribute('aria-checked', 'true');
		await userEvent.keyboard('{ArrowLeft}');
		await expect.element(desktopRadio).toHaveAttribute('aria-checked', 'true');
		await userEvent.keyboard('{ArrowLeft}');
		await expect.element(phoneRadio).toHaveAttribute('aria-checked', 'true');
	});

	it('renders plain human error copy with Retry fallback when only onReload is provided and strips raw codes', async () => {
		await page.viewport(1280, 800);
		const onReload = vi.fn();
		const host = inRoot(640, 560, 'light');
		await render(PreviewStage, {
			target: host,
			props: {
				title: 'Warung Kopi Menu',
				state: 'error',
				error: '429 · too_many_codes: ECONNREFUSED TypeError: failed fetch',
				onReload,
			},
		});

		expect(host.textContent).not.toMatch(/\b429\b|\b500\b|too_many_codes|ECONNREFUSED|TypeError/i);
		const retryBtn = page.getByRole('button', { name: /Retry|Try again|Start again/i });
		await expect.element(retryBtn).toBeVisible();
		await userEvent.click(retryBtn);
		expect(onReload).toHaveBeenCalledTimes(1);
	});

	it('adapts tablet inline stage (~450px) proportionally with zero horizontal overflow or clipped chrome', async () => {
		await page.viewport(820, 1180);
		const host = inRoot(450, 760, 'dark');
		await render(PreviewStage, {
			target: host,
			props: {
				title: 'Warung Kopi Menu',
				frameUrl: 'about:blank',
				shownUrl: 'https://very-long-subdomain-warung-kopi-bu-siti.nomi.app/orders/register',
				openUrl: 'https://warung-kopi.nomi.app',
				showDeviceSwitch: true,
			},
		});

		expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);
		const urlText = host.querySelector('.pvs-url-text') as HTMLElement;
		expect(getComputedStyle(urlText).textOverflow).toBe('ellipsis');
		expect(getComputedStyle(urlText).overflow).toBe('hidden');

		await userEvent.click(page.getByRole('radio', { name: 'Tablet' }));
		await tick();
		const tabletFrame = host.querySelector('[data-device-frame="tablet"]') as HTMLElement;
		expect(tabletFrame).not.toBeNull();
		const iframe = tabletFrame.querySelector('iframe') as HTMLIFrameElement;
		expect(iframe.getAttribute('style')).toContain('width: 768px');
		expect(iframe.getAttribute('style')).toContain('scale(');
		expect(tabletFrame.getBoundingClientRect().right).toBeLessThanOrEqual(host.getBoundingClientRect().right + 1);
		expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);
	});

	it('defaults mobile 390px and 320px to full-bleed square frame with compact bar and >=38px touch targets', async () => {
		for (const width of [390, 320]) {
			await page.viewport(width, 844);
			const host = inRoot(width, 720, 'dark');
			await render(PreviewStage, {
				target: host,
				props: {
					title: 'Warung Kopi Menu',
					frameUrl: 'about:blank',
					shownUrl: 'https://warung-kopi-bu-siti-super-long-address.nomi.app/menu',
					openUrl: 'https://warung-kopi.nomi.app',
					liveLabel: 'Live',
					device: 'phone',
					mobileLayout: true,
					showDeviceSwitch: true,
				},
			});

			const mobileFrame = host.querySelector('[data-device-frame="phone"]') as HTMLElement;
			expect(mobileFrame).not.toBeNull();
			const frameStyle = getComputedStyle(mobileFrame);
			expect(frameStyle.maxWidth).toBe('100%');
			expect(Math.round(parseFloat(frameStyle.borderRadius))).toBe(0);
			expect(frameStyle.backgroundColor).not.toBe('rgb(255, 255, 255)');
			expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);

			const controls = [...host.querySelectorAll('.pvs-icon-btn, .pvs-device-btn')] as HTMLElement[];
			expect(controls.length).toBeGreaterThanOrEqual(2);
			for (const control of controls) {
				const rect = control.getBoundingClientRect();
				expect(rect.width).toBeGreaterThanOrEqual(38);
				expect(rect.height).toBeGreaterThanOrEqual(38);
				expect(rect.right).toBeLessThanOrEqual(host.getBoundingClientRect().right + 1);
			}

			const urlText = host.querySelector('.pvs-url-text') as HTMLElement;
			expect(getComputedStyle(urlText).textOverflow).toBe('ellipsis');
			host.remove();
		}
	});

	it('renders sleek 40px browser bar with reload left, external link inside url pill, and subtle status dot right', async () => {
		await page.viewport(1280, 800);
		const liveHost = inRoot(840, 680, 'dark');
		await render(PreviewStage, {
			target: liveHost,
			props: {
				title: 'Warung Kopi Menu',
				frameUrl: 'about:blank',
				shownUrl: 'warung-kopi.apps.nomi.build',
				openUrl: 'https://warung-kopi.apps.nomi.build',
				liveLabel: 'live',
			},
		});

		const bar = liveHost.querySelector('.pvs-bar') as HTMLElement;
		const reloadBtn = liveHost.querySelector('button[aria-label="Reload"]') as HTMLButtonElement;
		const urlPill = liveHost.querySelector('.pvs-url-pill') as HTMLElement;
		const openLink = liveHost.querySelector('a[aria-label="Open in a new tab"]') as HTMLAnchorElement;
		const statusEl = liveHost.querySelector('[data-sandbox-status]') as HTMLElement;
		expect(Math.round(bar.getBoundingClientRect().height)).toBe(40);
		expect(reloadBtn.getBoundingClientRect().right).toBeLessThanOrEqual(urlPill.getBoundingClientRect().left + 1);
		expect(urlPill.contains(openLink)).toBe(true);
		expect(statusEl.getBoundingClientRect().left).toBeGreaterThanOrEqual(urlPill.getBoundingClientRect().right - 1);
		expect(statusEl.querySelector('.pvs-sb-dot')).not.toBeNull();
		expect(statusEl.textContent?.trim()).toBe('Live');
		liveHost.remove();

		const sbHost = inRoot(840, 680, 'light');
		await render(PreviewStage, {
			target: sbHost,
			props: {
				title: 'Warung Kopi Menu',
				frameUrl: 'about:blank',
				sandboxOn: true,
				sandboxPhase: 'running',
			},
		});
		const sbStatus = sbHost.querySelector('[data-sandbox-status]') as HTMLElement;
		expect(sbStatus.querySelector('.pvs-sb-dot')).not.toBeNull();
		expect(sbStatus.textContent?.trim()).toBe('Sandbox running');
		sbHost.remove();
	});

	it('renders Desktop preview 100% full-bleed edge-to-edge with zero card frame at desktop and narrow container widths', async () => {
		for (const [vw, hostW] of [
			[1280, 920],
			[820, 450],
		] as const) {
			await page.viewport(vw, 800);
			const host = inRoot(hostW, 700, 'dark');
			await render(PreviewStage, {
				target: host,
				props: {
					title: 'Warung Kopi Menu',
					frameUrl: 'about:blank',
					showDeviceSwitch: true,
				},
			});

			const stage = host.querySelector('.pvs-stage') as HTMLElement;
			const deskStage = host.querySelector('.pvs-desk-stage') as HTMLElement;
			const deskFrame = host.querySelector('.pvs-desk-frame') as HTMLElement;
			expect(stage).not.toBeNull();
			expect(deskStage).not.toBeNull();
			expect(deskFrame).not.toBeNull();

			const deskStageStyle = getComputedStyle(deskStage);
			expect(deskStageStyle.paddingTop).toBe('0px');
			expect(deskStageStyle.paddingRight).toBe('0px');
			expect(deskStageStyle.paddingBottom).toBe('0px');
			expect(deskStageStyle.paddingLeft).toBe('0px');

			const deskFrameStyle = getComputedStyle(deskFrame);
			expect(deskFrameStyle.borderRadius).toBe('0px');
			expect(deskFrameStyle.borderTopWidth).toBe('0px');
			expect(deskFrameStyle.boxShadow).toBe('none');

			const stageRect = stage.getBoundingClientRect();
			const frameRect = deskFrame.getBoundingClientRect();
			expect(Math.round(frameRect.width)).toBe(Math.round(stageRect.width));
			expect(Math.round(frameRect.left)).toBe(Math.round(stageRect.left));
			expect(Math.round(frameRect.right)).toBe(Math.round(stageRect.right));
			host.remove();
		}
	});

	it('keeps mobile 430px address bar controls inside the bar without clipping and fills mobile iframe 100% width', async () => {
		await page.viewport(430, 932);
		const host = inRoot(430, 700, 'dark');
		await render(PreviewStage, {
			target: host,
			props: {
				title: 'Warung Kopi Menu',
				frameUrl: 'about:blank',
				shownUrl: 'warung-kopi-menu.apps.nomi.build',
				liveLabel: 'Live',
				mobileLayout: true,
				device: 'phone',
				showAddressBar: true,
				showDeviceSwitch: true,
			},
		});

		const bar = host.querySelector('.pvs-bar') as HTMLElement;
		const devGroup = host.querySelector('.pvs-device-group') as HTMLElement;
		const iframe = host.querySelector('iframe') as HTMLIFrameElement;
		expect(bar).not.toBeNull();
		expect(devGroup).not.toBeNull();
		expect(iframe).not.toBeNull();

		const barRect = bar.getBoundingClientRect();
		const devRect = devGroup.getBoundingClientRect();
		const frameRect = iframe.getBoundingClientRect();
		expect(devRect.top).toBeGreaterThanOrEqual(barRect.top);
		expect(devRect.bottom).toBeLessThanOrEqual(barRect.bottom);
		expect(Math.round(frameRect.width)).toBe(430);
		host.remove();
	});
});

describe('the app stays on screen while Koda builds', () => {
	const speaking = "<script>setTimeout(() => parent.postMessage({ type: 'nomi:canvas-ready' }, '*'), 400); addEventListener('message', (event) => parent.postMessage({ type: 'heard', message: event.data }, '*'));</" + 'script>';
	const appAt = (body: string) => URL.createObjectURL(new Blob([`<h1>${body}</h1>${speaking}`], { type: 'text/html' }));
	const shownFrames = (host: HTMLElement) => [...host.querySelectorAll<HTMLIFrameElement>('.pvs-stack iframe')];

	async function stage(note: PreviewLive['note'] = null, more: Partial<PreviewLive> = {}, props: Record<string, unknown> = {}) {
		await page.viewport(1280, 800);
		const host = inRoot(920, 700, 'light');
		const frames = new PreviewFrames(() => '/');
		const live: PreviewLive = { frames, note, picture: null, place: () => ({ scrollX: 0, scrollY: 240 }), onswap: vi.fn(), ...more };
		if (!('frameUrl' in props)) frames.serve(appAt('one'), 1);
		await render(PreviewStage, { target: host, props: { title: 'Kopi Teduh', frameUrl: 'about:blank', sandboxOn: true, sandboxPhase: 'running', live, ...props } });
		return { host, frames, live };
	}

	it('the next version loads behind and takes over in place, where you were', async () => {
		const heard: unknown[] = [];
		const listen = (event: MessageEvent) => (event.data as { type?: string })?.type === 'heard' && heard.push(event.data.message);
		window.addEventListener('message', listen);
		const { host, frames, live } = await stage();
		await vi.waitFor(() => expect(shownFrames(host)).toHaveLength(1));
		await new Promise((done) => setTimeout(done, 700));
		frames.serve(appAt('two'), 2);
		await vi.waitFor(() => expect(shownFrames(host)).toHaveLength(2));
		const behind = shownFrames(host)[1];
		expect([behind.inert, getComputedStyle(behind).opacity]).toEqual([true, '0']);
		await vi.waitFor(() => expect(shownFrames(host)).toEqual([behind]));
		expect(behind.inert).toBe(false);
		expect(live.onswap).toHaveBeenCalledOnce();
		await vi.waitFor(() => expect(heard).toContainEqual({ type: 'nomi:preview-sync', scrollX: 0, scrollY: 240 }));
		window.removeEventListener('message', listen);
	});

	it('says it is a starter, and never shows a percentage', async () => {
		const { host } = await stage('starter');
		await expect.element(page.getByText(m.preview_starter(), { exact: true })).toBeVisible();
		expect(host.textContent).not.toContain('%');
	});

	it('shows the last picture while the app sleeps, and one tap wakes it', async () => {
		const wake = vi.fn();
		await stage('asleep', { picture: 'data:image/gif;base64,R0lGODlhAQABAAAAACw=' }, { frameUrl: null, sandboxPhase: 'stopped', onRetry: wake });
		const button = page.getByRole('button', { name: m.preview_wake() });
		await button.click();
		expect(wake).toHaveBeenCalledOnce();
	});

	it('says in plain words that it is on its way when there is nothing to show yet', async () => {
		const { host } = await stage(null, {}, { frameUrl: null, sandboxPhase: 'starting' });
		await expect.element(page.getByRole('heading', { name: m.preview_starting() })).toBeVisible();
		expect(host.textContent).not.toMatch(/sandbox|terminal/i);
	});
});

describe('the page address', () => {
	const address = () => page.getByRole('textbox', { name: m.preview_page_address() });
	const show = async (props: Record<string, unknown> = {}, width = 840) => {
		await page.viewport(Math.max(width, 320), 800);
		const host = inRoot(width, 680, 'light');
		const onNavigate = vi.fn();
		const shown = await render(PreviewStage, { target: host, props: { title: 'Kopi Teduh', frameUrl: 'about:blank', path: '/menu', onNavigate, ...props } });
		return { host, onNavigate, shown };
	};

	it('shows the page on screen and opens the one typed', async () => {
		const { onNavigate } = await show();
		await expect.element(address()).toHaveValue('/menu');
		await address().fill('laporan?bulan=6');
		await userEvent.keyboard('{Enter}');
		expect(onNavigate).toHaveBeenCalledExactlyOnceWith('/laporan?bulan=6');
	});

	it('follows the app as it moves, but never over what is being typed', async () => {
		const { shown } = await show();
		await shown.rerender({ path: '/keranjang' });
		await expect.element(address()).toHaveValue('/keranjang');
		await address().fill('/lap');
		await shown.rerender({ path: '/bayar' });
		await expect.element(address()).toHaveValue('/lap');
		await userEvent.keyboard('{Escape}');
		await expect.element(address()).toHaveValue('/bayar');
	});

	it('keeps the published address in front of the page', async () => {
		const { host } = await show({ shownUrl: 'warung-kopi.nomi.app', openUrl: 'https://warung-kopi.nomi.app' });
		expect(host.querySelector('.pvs-url-text')?.textContent).toBe('warung-kopi.nomi.app');
		await expect.element(address()).toHaveValue('/menu');
	});

	it('draws one focus ring, around the whole address', async () => {
		const { host } = await show();
		await address().click();
		const input = host.querySelector('input') as HTMLInputElement;
		expect(getComputedStyle(input).outlineStyle).toBe('none');
		expect(getComputedStyle(input).boxShadow).toBe('none');
		await vi.waitFor(() => expect(getComputedStyle(host.querySelector('.pvs-url-pill') as HTMLElement).boxShadow).not.toBe('none'));
	});

	it.each([
		[true, 'Creating environment'],
		[false, 'Continuing environment'],
	])('says whether the environment is made or continued while it wakes (%s)', async (creating, says) => {
		const { host } = await show({ frameUrl: null, sandboxOn: true, sandboxPhase: 'waking', creating });
		await expect.element(page.getByText(says, { exact: true }).first()).toBeVisible();
		expect(host.textContent).not.toMatch(/browser|WebContainer/i);
	});

	it('has nothing to type into while no app is on screen', async () => {
		const { host } = await show({ frameUrl: null, sandboxOn: true, sandboxPhase: 'starting' });
		expect(host.querySelector('input')).toBeNull();
	});

	it('fits a phone, tall enough for a thumb and without zooming the page', async () => {
		for (const width of [390, 320]) {
			const { host } = await show({ mobileLayout: true, device: 'phone', showDeviceSwitch: true, shownUrl: 'warung-kopi-bu-siti-panjang.nomi.app', openUrl: 'https://warung-kopi.nomi.app' }, width);
			const input = host.querySelector('input') as HTMLInputElement;
			expect(input.getBoundingClientRect().height).toBeGreaterThanOrEqual(38);
			expect(input.getBoundingClientRect().width).toBeGreaterThanOrEqual(80);
			expect(getComputedStyle(input).fontSize).toBe('16px');
			expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);
			host.remove();
		}
	});
});
