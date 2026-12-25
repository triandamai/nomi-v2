import { m } from '$lib/paraglide/messages';
import type { Kind, Picked } from './bridge';

const KIND_WORDS: Record<Kind, () => string> = {
	button: m.canvas_kind_button,
	link: m.canvas_kind_link,
	heading: m.canvas_kind_heading,
	text: m.canvas_kind_text,
	image: m.canvas_kind_image,
	video: m.canvas_kind_video,
	icon: m.canvas_kind_icon,
	field: m.canvas_kind_field,
	list: m.canvas_kind_list,
	item: m.canvas_kind_item,
	nav: m.canvas_kind_nav,
	header: m.canvas_kind_header,
	footer: m.canvas_kind_footer,
	form: m.canvas_kind_form,
	table: m.canvas_kind_table,
	card: m.canvas_kind_card,
	part: m.canvas_kind_part,
};

export const kindWord = (kind: Kind): string => KIND_WORDS[kind]();

export const kindWords = (): Record<Kind, string> => Object.fromEntries(Object.entries(KIND_WORDS).map(([kind, word]) => [kind, word()])) as Record<Kind, string>;

export const partName = ({ kind, name }: Pick<Picked, 'kind' | 'name'>): string => (name ? m.canvas_named({ kind: kindWord(kind), name }) : kindWord(kind));

export const pagePath = (page: string): string => page.split(/[?#]/)[0].replace(/(.)\/+$/, '$1') || '/';

export function aboutPart(picked: Picked): string {
	const part = partName(picked);
	const page = pagePath(picked.page);
	if (!picked.at || !('path' in picked.at)) return m.canvas_about_bare({ part, page });
	const place = 'line' in picked.at ? m.canvas_place({ path: picked.at.path, line: picked.at.line }) : picked.at.path;
	return m.canvas_about({ part, page, place });
}
