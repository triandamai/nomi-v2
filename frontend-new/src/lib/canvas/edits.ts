import { readPlace, type Place } from './bridge';
import { choiceOf, isScreens, isStyle, type Screens, type Shape, type StyleId } from './styles';
import { readThemeSet, type ThemeSet } from './theme';

export type StyleSet = Partial<Record<StyleId, string | null>>;

export type Change =
	| { kind: 'text'; from: string; to: string }
	| { kind: 'style'; set: StyleSet; screens: Screens; shape: Shape }
	| { kind: 'image'; from: string | null; to: string; alt: string | null }
	| { kind: 'link'; from: string | null; to: string }
	| { kind: 'theme'; set: ThemeSet }
	| { kind: 'move'; steps: number; past?: Place | null }
	| { kind: 'copy' }
	| { kind: 'remove' };

export type Edit = { id: string; at: Place; tag: string; change: Change };
export type Why = 'changed' | 'from_data' | 'not_supported';
export type Refused = { id: string; why: Why };
export type SaveAnswer = { version: number | null; before: number | null; saved: string[]; refused: Refused[] };

export const TEXT_MAX = 500;
const ADDRESS_MAX = 1000;
const STEPS_MAX = 50;
const SAFE_LINK = /^(https?:\/\/|mailto:|tel:|\/(?!\/)|#|[\w-]+(\.html)?([?#/]|$))/i;
const SAFE_IMAGE = /^(https?:\/\/|\/(?!\/)|[\w.-]+(\/[\w.-]+)*$)/i;

type Raw = Record<string, unknown>;
const record = (value: unknown): Raw | null => (value && typeof value === 'object' && !Array.isArray(value) ? (value as Raw) : null);
const said = (value: unknown): string | null => (typeof value === 'string' ? value : null);

export const isSafeLink = (address: string): boolean => address.length <= ADDRESS_MAX && SAFE_LINK.test(address);
export const isSafeImage = (address: string): boolean => address.length <= ADDRESS_MAX && SAFE_IMAGE.test(address);
export const oneLine = (text: string): string => text.replace(/\s+/g, ' ').trim();

function readStyles(value: unknown): StyleSet | null {
	const entries = Object.entries(record(value) ?? {});
	const known = entries.length > 0 && entries.every(([id, choice]) => isStyle(id) && (choice === null || (typeof choice === 'string' && choiceOf(id, choice) !== null)));
	return known ? (Object.fromEntries(entries) as StyleSet) : null;
}

function readChange(value: unknown): Change | null {
	const raw = record(value);
	switch (raw?.kind) {
		case 'text': {
			const from = said(raw.from);
			const to = said(raw.to);
			return from && to && oneLine(to) && to.length <= TEXT_MAX ? { kind: 'text', from: oneLine(from), to: oneLine(to) } : null;
		}
		case 'style': {
			const set = readStyles(raw.set);
			const shape = record(raw.shape);
			return set && isScreens(raw.screens) ? { kind: 'style', set, screens: raw.screens, shape: { control: shape?.control === true, row: shape?.row === true } } : null;
		}
		case 'image': {
			const to = said(raw.to);
			return to && isSafeImage(to) ? { kind: 'image', from: said(raw.from), to, alt: said(raw.alt)?.slice(0, TEXT_MAX) ?? null } : null;
		}
		case 'link': {
			const to = said(raw.to);
			return to && isSafeLink(to) ? { kind: 'link', from: said(raw.from), to } : null;
		}
		case 'theme': {
			const set = readThemeSet(raw.set);
			return set && { kind: 'theme', set };
		}
		case 'move':
			return Number.isInteger(raw.steps) && raw.steps !== 0 && Math.abs(raw.steps as number) <= STEPS_MAX ? { kind: 'move', steps: raw.steps as number, past: readPlace(raw.past) } : null;
		case 'copy':
		case 'remove':
			return { kind: raw.kind };
		default:
			return null;
	}
}

export function readEdits(value: unknown): { edits: Edit[]; refused: Refused[] } {
	const edits: Edit[] = [];
	const refused: Refused[] = [];
	for (const one of Array.isArray(value) ? value : []) {
		const raw = record(one);
		const id = said(raw?.id)?.slice(0, 80);
		if (!raw || !id) continue;
		const at = readPlace(raw.at);
		const change = readChange(raw.change);
		if (at && change) edits.push({ id, at, tag: said(raw.tag)?.slice(0, 40) ?? '', change });
		else refused.push({ id, why: 'not_supported' });
	}
	return { edits, refused };
}

export type Look = {
	text: 'fixed' | 'data' | 'none';
	one: boolean;
	style: boolean;
	bySize: boolean;
	differs: StyleId[];
	hiddenOn: Screens | null;
	link: boolean;
	picture: boolean;
	up: number;
	down: number;
	order: boolean;
	fromData: boolean;
};
