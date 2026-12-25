import type { Look } from '$lib/canvas/edits';
import type { Place } from '$lib/canvas/bridge';
import type { Screens } from '$lib/canvas/styles';
import { addressTarget, isWhy, styleStep, tailwindIn, textTarget } from './apply';
import { differs } from './classes';
import { locate, type ReadFile, Sources } from './locate';

export type Asked = { at: Place; tag: string; text: string | null; href: string | null; src: string | null };

const NOTHING: Look = { text: 'none', one: false, style: false, bySize: false, differs: [], hiddenOn: null, link: false, picture: false, up: 0, down: 0, order: false, fromData: false };
const HARMLESS = { kind: 'style', set: { weight: 'medium' }, screens: 'all', shape: { control: false, row: false } } as const;

function hiddenOn(classes: string[]): Screens | null {
	if (classes.includes('hidden') && !classes.some((name) => /^(sm|md|lg):(block|flex|grid|inline)/.test(name))) return 'all';
	if (classes.includes('max-md:hidden')) return 'phone';
	return classes.includes('md:hidden') ? 'large' : null;
}

export async function lookAt({ at, tag, text, href, src }: Asked, read: ReadFile): Promise<Look> {
	const sources = new Sources(read);
	const found = await locate(sources, at, tag, text);
	if (isWhy(found)) return { ...NOTHING, text: text === null ? 'none' : found === 'from_data' ? 'data' : 'none', fromData: found === 'from_data' };
	const { source, part } = found;
	const tailwind = await tailwindIn(read)(source);
	const [said, link, picture] = await Promise.all([
		text === null ? null : textTarget(sources, found, text),
		href === null ? null : addressTarget(sources, found, 'href', href),
		src === null ? null : addressTarget(sources, found, 'src', src),
	]);
	const style = !isWhy(styleStep(source, part, HARMLESS, tailwind, []));
	const classes = (part.attributes.get(source.code.classAttribute)?.pieces ?? []).map((piece) => piece.text).join(' ');
	const place = part.neighbours.findIndex((one) => one.start === part.start);
	const order = part.loose && !part.repeated && place >= 0;
	return {
		text: said === null ? 'none' : isWhy(said) ? (said === 'from_data' ? 'data' : 'none') : 'fixed',
		one: said !== null && !isWhy(said) && said.piece !== part.words,
		style,
		bySize: style && tailwind,
		differs: tailwind ? differs(classes) : [],
		hiddenOn: hiddenOn(classes.split(/\s+/)),
		link: link !== null && !isWhy(link),
		picture: picture !== null && !isWhy(picture),
		up: order ? place : 0,
		down: order ? part.neighbours.length - 1 - place : 0,
		order,
		fromData: part.repeated || said === 'from_data' || picture === 'from_data',
	};
}
