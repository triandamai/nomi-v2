import { GROUP_KEYS, GROUPS, labelOf } from '$refs/categories';
import type { RefLabels } from '$refs/ref-labels';
import { UnknownCategoryError } from '$refs/search-query';
import { contactSheet, largePictures } from './contact-sheet';
import type { Agent } from './agent-keys';
import { BadArgument, searchArguments, textOf, type Arguments } from './mcp-arguments';
import { NEW_REF_SCHEMA, newRefArguments } from './new-ref-arguments';
import { PictureProblem } from './picture-problem';
import { pictureKey, pictureStore, type PictureSize } from './pictures';
import { describeRefs, openRef, type RefNotes } from './refs';
import { saveNewRef } from './save-ref';
import { countCategories, searchRefs, type SearchPage } from './search';

const DESIGNS_PER_PAGE = 24;
const LONGEST_NOTE = 160;

type Part = { type: 'text'; text: string } | { type: 'image'; data: string; mimeType: 'image/jpeg' };
export type Caller = Agent & { origin: string };
export type ToolAnswer = { content: Part[]; isError?: true };

const text = (words: string): Part => ({ type: 'text', text: words });
const image = (jpeg: Buffer): Part => ({ type: 'image', data: jpeg.toString('base64'), mimeType: 'image/jpeg' });
const refused = (words: string): ToolAnswer => ({ content: [text(words)], isError: true });

const categorySchema = (group: (typeof GROUP_KEYS)[number]) => ({
	description: `${GROUPS[group].label}: one key from list_categories, or a list. ${GROUPS[group].picks === 'any' ? 'A design fits when it has any of them.' : 'A design must have all of them.'}`,
	anyOf: [{ type: 'string' }, { type: 'array', items: { type: 'string' } }],
});

const READING_TOOLS = [
	{
		name: 'list_categories',
		title: 'List the categories',
		description: 'Every type, topic, style, way to build, subject and character in the library, with its key, its rule and how many designs it has. Call it once before searching.',
		inputSchema: { type: 'object', properties: {}, additionalProperties: false },
		annotations: { readOnlyHint: true },
	},
	{
		name: 'search_refs',
		title: 'Search designs',
		description: `Find designs that fit every category you give. Answers with ${DESIGNS_PER_PAGE} designs a page, in a new order each time, with their notes and one picture where each design carries its number.`,
		inputSchema: {
			type: 'object',
			properties: {
				...Object.fromEntries(GROUP_KEYS.map((group) => [group, categorySchema(group)])),
				text: { type: 'string', description: 'English words that must be in the title, maker or notes. Try categories first.' },
				page: { type: 'integer', minimum: 1, description: 'The next page of the same search. Send the same mix with it.' },
				mix: { type: 'string', description: 'The order of an earlier search, so its next page has no repeats.' },
				notes_only: { type: 'boolean', description: 'true: only written notes that have no picture.' },
				pictures: { type: 'boolean', description: 'false: leave the picture out.' },
			},
			additionalProperties: false,
		},
		annotations: { readOnlyHint: true },
	},
	{
		name: 'open_ref',
		title: 'Open one design',
		description: 'One design with a large picture (a long page comes in parts), its notes, categories, colours and source.',
		inputSchema: { type: 'object', properties: { id: { type: 'string', description: 'The id from search_refs.' } }, required: ['id'], additionalProperties: false },
		annotations: { readOnlyHint: true },
	},
];

const SAVE_TOOL = {
	name: 'save_ref',
	title: 'Add a design',
	description: 'Add a design to the library, with its categories and what to learn from it. It waits until a person on the team has checked it. A picture that is already in the library is not added again.',
	inputSchema: NEW_REF_SCHEMA,
	annotations: { readOnlyHint: false, destructiveHint: false },
};

export const toolsFor = ({ canAdd }: Caller) => (canAdd ? [...READING_TOOLS, SAVE_TOOL] : READING_TOOLS);

async function pictureOf(id: string, size: PictureSize): Promise<Uint8Array | null> {
	try {
		const stream = await pictureStore(process.env).read(pictureKey(id, size));
		return stream && new Uint8Array(await new Response(stream).arrayBuffer());
	} catch (problem) {
		console.error(`The ${size} picture of ${id} could not be read.`, problem);
		return null;
	}
}

async function listCategories(): Promise<ToolAnswer> {
	const counts = await countCategories({ page: 1, mix: '', textCards: false });
	const groups = GROUP_KEYS.map((group) => {
		const lines = GROUPS[group].options.map(({ key, label, about }) => `- ${key}: ${label} (${counts[group][key] ?? 0})${about ? `. ${about}` : ''}`);
		return `## ${group}\n${GROUPS[group].label}. ${GROUPS[group].picks === 'any' ? 'Any of those you give.' : 'All of those you give.'}\n${lines.join('\n')}`;
	});
	return { content: [text(groups.join('\n\n'))] };
}

const clip = (note: string) => (note.length > LONGEST_NOTE ? `${note.slice(0, LONGEST_NOTE - 1).trimEnd()}…` : note);

const labelLines = (ref: RefLabels) =>
	GROUP_KEYS.flatMap((group) => {
		const keys = [ref[group]].flat();
		return keys.length ? [`${GROUPS[group].label}: ${keys.map((key) => labelOf(group, key)).join(', ')}`] : [];
	});

function describe(ref: RefNotes, number: number): string {
	const notes = [ref.take && `Take: ${clip(ref.take)}`, ref.skip && `Skip: ${clip(ref.skip)}`].filter(Boolean);
	return [`${number}. ${ref.title} (id ${ref.id})`, labelLines(ref).join(' · '), ...notes].join('\n   ');
}

function nothingFits({ wider }: SearchPage): string {
	if (!wider.length) return 'No design fits this. Call list_categories to see what the library has.';
	return `No design fits all of this. Try it with less:\n${wider.map(({ without, total }) => `- Without ${without}: ${total}`).join('\n')}`;
}

async function search(args: Arguments): Promise<ToolAnswer> {
	const { input, withPictures } = searchArguments(args);
	const found = await searchRefs(input, DESIGNS_PER_PAGE);
	if (!found.total) return { content: [text(nothingFits(found))] };
	if (!found.refs.length) return { content: [text(`There is no page ${input.page}. This search has ${found.pageCount}.`)] };
	const notes = await describeRefs(found.refs.map(({ id }) => id));
	const next = input.page < found.pageCount ? `For more, search again with page: ${input.page + 1} and mix: "${input.mix}".` : 'That is the last page.';
	const words = text(`${found.total} designs fit. Page ${input.page} of ${found.pageCount}. ${next}\n\n${notes.map((ref, at) => describe(ref, at + 1)).join('\n\n')}`);
	if (!withPictures || input.textCards) return { content: [words] };
	return { content: [words, image(await contactSheet(await Promise.all(notes.map(({ id }) => pictureOf(id, 'small')))))] };
}

async function open(args: Arguments): Promise<ToolAnswer> {
	const id = textOf(args, 'id') ?? '';
	const ref = await openRef(id);
	if (ref?.state !== 'live') return refused(`There is no design with the id "${id}". Use an id from search_refs.`);
	const picture = ref.width ? await pictureOf(ref.id, 'large') : null;
	const { pictures, isCut } = picture ? await largePictures(picture) : { pictures: [], isCut: false };
	const lines = [
		`${ref.title} (id ${ref.id})`,
		ref.maker && `Made by: ${ref.maker}`,
		...labelLines(ref),
		ref.take && `Take: ${ref.take}`,
		ref.skip && `Skip: ${ref.skip}`,
		ref.palette.length && `Colours: ${ref.palette.join(', ')}`,
		ref.sourceUrl && `Source: ${ref.sourceUrl}`,
		pictures.length > 1 && `The page is long, so it comes in ${pictures.length} pictures from top to bottom.${isCut ? ' The end is left out.' : ''}`,
	];
	return { content: [text(lines.filter(Boolean).join('\n')), ...pictures.map(image)] };
}

async function save(args: Arguments, { canAdd, keyId, origin }: Caller): Promise<ToolAnswer> {
	if (!canAdd) return refused('This key can search but not add. Make a key that can add on the People page.');
	const ref = newRefArguments(args);
	const { id, uploadToken } = await saveNewRef(ref, keyId);
	if (!uploadToken) return { content: [text(`Saved "${ref.title}" (id ${id}). It waits until a person on the team checks it: ${origin}/ref/${id}`)] };
	const lines = [
		`Saved the notes of "${ref.title}" (id ${id}). Now upload its picture within an hour, or the notes are dropped:`,
		`curl -T picture.png -H "Content-Type: application/octet-stream" ${origin}/api/uploads/${uploadToken}`,
		`After that it waits until a person on the team checks it: ${origin}/ref/${id}`,
	];
	return { content: [text(lines.join('\n'))] };
}

const CALLS: Record<string, (args: Arguments, caller: Caller) => Promise<ToolAnswer>> = { list_categories: listCategories, search_refs: search, open_ref: open, save_ref: save };

export const isTool = (name: string) => Object.hasOwn(CALLS, name);

export async function callTool(name: string, args: Arguments, caller: Caller): Promise<ToolAnswer> {
	try {
		return await CALLS[name](args, caller);
	} catch (problem) {
		if ([BadArgument, UnknownCategoryError, PictureProblem].some((kind) => problem instanceof kind)) return refused((problem as Error).message);
		throw problem;
	}
}
