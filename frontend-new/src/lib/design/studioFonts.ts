import { googleFontsHref } from './openPencilCanvas';

export type FontPage = Pick<Document, 'getElementById' | 'createElement' | 'head' | 'fonts'>;

const LINK_ID = 'nomi-design-studio-fonts';

function stylesheetReady(href: string, page: FontPage): Promise<boolean> {
	const current = page.getElementById(LINK_ID) as HTMLLinkElement | null;
	if (current?.href === href && current.dataset.ready) return Promise.resolve(true);
	const link = current ?? page.createElement('link');
	return new Promise((resolve) => {
		link.addEventListener(
			'load',
			() => {
				link.dataset.ready = 'true';
				resolve(true);
			},
			{ once: true },
		);
		link.addEventListener(
			'error',
			() => {
				link.remove();
				resolve(false);
			},
			{ once: true },
		);
		if (link.href === href) return;
		delete link.dataset.ready;
		link.id = LINK_ID;
		link.rel = 'stylesheet';
		link.href = href;
		if (!current) page.head.appendChild(link);
	});
}

export async function loadStudioFonts(wanted: { families: string[]; faces: string[] }, page: FontPage = document): Promise<boolean> {
	const href = googleFontsHref(wanted.families);
	if (!href || !(await stylesheetReady(href, page))) return false;
	await Promise.allSettled(wanted.faces.map((face) => page.fonts.load(face)));
	return true;
}
