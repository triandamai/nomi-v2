import { page } from 'vitest/browser';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import '$lib/ui/tokens.css';
import type { MadeLink, TryLink } from '$lib/projects/share';
import ShareDialog from './ShareDialog.svelte';

const link = (id = 's1'): TryLink => ({ id, url: `https://${id.repeat(16)}.cobain.app/`, created_at: '2026-12-25T07:02:00Z', expires_at: '2027-01-01T07:02:00Z' });

async function draw(props: Record<string, unknown> = {}, made: MadeLink[] = [{ link: link() }]) {
	const target = document.createElement('div');
	target.setAttribute('data-nv-root', '');
	document.body.append(target);
	const copied = vi.spyOn(navigator.clipboard, 'writeText').mockResolvedValue();
	const make = vi.fn(async () => (made.length > 1 ? made.shift()! : made[0]));
	const turnOff = vi.fn(async (_: string) => true);
	const onclose = vi.fn();
	const onhelp = vi.fn();
	const view = await render(ShareDialog, { target, props: { open: true, name: 'Kasir Kopi Senja', closedBy: null, make, turnOff, language: 'en', timeZone: 'Asia/Jakarta', touch: false, onhelp, onclose, ...props } });
	return { target, make, turnOff, copied, onhelp, onclose, view };
}

const field = () => page.getByRole('textbox', { name: 'Link to your app' });

describe('ShareDialog', () => {
	afterEach(() => vi.restoreAllMocks());

	it('one click makes the link and copies it', async () => {
		const { make, copied, target } = await draw();
		await expect.element(field()).toHaveValue(link().url);
		expect(make).toHaveBeenCalledOnce();
		expect(copied).toHaveBeenCalledExactlyOnceWith(link().url);
		await expect.element(page.getByRole('button', { name: 'Copied' })).toBeVisible();
		await expect.element(page.getByText('People can try it, not change it.')).toBeVisible();
		await expect.element(page.getByText('Anyone with this link')).toBeVisible();
		await expect.element(page.getByText(/^January 1.*14:02$/)).toBeVisible();
		expect(target.querySelector('svg[data-qr] path')?.getAttribute('d')?.length).toBeGreaterThan(1000);
	});

	it('if copying is refused the link can be selected', async () => {
		const { copied } = await draw();
		await expect.element(page.getByRole('button', { name: 'Copied' })).toBeVisible();
		copied.mockRejectedValue(new DOMException('no', 'NotAllowedError'));
		await page.getByRole('button', { name: 'Copied' }).click();
		await expect.element(page.getByText(/The link is selected/)).toBeVisible();
		const input = field().element() as HTMLInputElement;
		expect(document.activeElement).toBe(input);
		expect([input.selectionStart, input.selectionEnd]).toEqual([0, link().url.length]);
	});

	it('a link that is turned off offers a new one', async () => {
		const { make, turnOff } = await draw({}, [{ link: link('s1') }, { link: link('s2') }]);
		await page.getByRole('button', { name: 'Turn off link' }).click();
		await expect.element(page.getByText(/won’t be able to open it any more/)).toBeVisible();
		expect(turnOff).not.toHaveBeenCalled();
		await page.getByRole('button', { name: 'Turn off', exact: true }).click();
		expect(turnOff).toHaveBeenCalledExactlyOnceWith('s1');
		await expect.element(page.getByText('The link is off. Nobody can open it any more.')).toBeVisible();
		await expect.element(field()).not.toBeInTheDocument();
		await page.getByRole('button', { name: 'Make a new link' }).click();
		await expect.element(field()).toHaveValue(link('s2').url);
		expect(make).toHaveBeenCalledTimes(2);
	});

	it('says why the last one was closed before making another', async () => {
		const { make } = await draw({ closedBy: 'reports' });
		await expect.element(page.getByText('Your last link was closed because people reported it.')).toBeVisible();
		expect(make).not.toHaveBeenCalled();
		await page.getByRole('button', { name: 'Make a new link' }).click();
		await expect.element(field()).toBeVisible();
	});

	it('a link the Nomi team closed leads to help, not to a new one', async () => {
		const { make, onhelp } = await draw({ closedBy: 'staff' });
		await expect.element(page.getByText(/The Nomi team closed your link/)).toBeVisible();
		const help = page.getByRole('link', { name: 'Ask the Nomi team for help' });
		await expect.element(help).toHaveAttribute('href', '/settings/help');
		(help.element() as HTMLElement).addEventListener('click', (event) => event.preventDefault());
		await help.click();
		expect(onhelp).toHaveBeenCalledOnce();
		await expect.element(page.getByRole('button', { name: 'Make a new link' })).not.toBeInTheDocument();
		expect(make).not.toHaveBeenCalled();
	});

	it('tries again when the link couldn’t be made', async () => {
		const { make } = await draw({}, [{ refused: 'failed' }, { link: link() }]);
		await expect.element(page.getByText('The link couldn’t be made. Try again.')).toBeVisible();
		await page.getByRole('button', { name: 'Try again' }).click();
		await expect.element(field()).toHaveValue(link().url);
		expect(make).toHaveBeenCalledTimes(2);
	});

	it('on a phone it opens the phone’s own share sheet, without a code to scan', async () => {
		await page.viewport(390, 844);
		const sent = vi.fn(async (_: ShareData) => {});
		Object.defineProperty(navigator, 'share', { value: sent, configurable: true });
		const { target } = await draw({ touch: true });
		await expect.element(field()).toBeVisible();
		await vi.waitFor(() => expect(sent).toHaveBeenCalledExactlyOnceWith({ title: 'Kasir Kopi Senja', url: link().url }));
		await expect.element(page.getByRole('button', { name: 'Send link' })).toHaveAttribute('data-variant', 'primary');
		await page.getByRole('button', { name: 'Send link' }).click();
		expect(sent).toHaveBeenCalledTimes(2);
		expect(target.querySelector('svg[data-qr]')).toBeNull();
		const sizes = [...target.querySelectorAll('.sd-body button, .sd-field')].map((one) => one.getBoundingClientRect().height);
		expect(Math.min(...sizes)).toBeGreaterThanOrEqual(44);
		await page.viewport(1280, 800);
	});
});
