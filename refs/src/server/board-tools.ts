import { isDesign, isTemplate, swapTiles, TEMPLATES, withTemplate, type TemplateKey } from '$refs/moodboard';
import { boardPicture } from './board-picture';
import { makeBoard, MOST_DESIGNS, openBoard, saveBoard, withDesigns, type Board } from './boards';
import { sql } from './db';
import { BadArgument, refuseUnknown, textOf, type Arguments } from './mcp-arguments';
import { image, pictureOf, text, type Caller, type ToolAnswer } from './tool-answer';

const templateKeys = TEMPLATES.map(({ key }) => key);
const template = { type: 'string', enum: templateKeys, description: 'The layout: six, twelve, or 23 places as rising or corner. Leave it out to get the smallest that fits.' };
const list = (description: string) => ({ type: 'array', items: { type: 'string' }, description });
const id = { type: 'string', description: 'The id of the moodboard.' };

export const BOARD_TOOLS = [
	{
		name: 'make_moodboard',
		title: 'Make a moodboard',
		description: 'Put designs from the library on a moodboard with a big title. Each goes where its shape fits best. People on the team see the same board and can rearrange it. 6, 12 or 23 designs fill a template completely.',
		inputSchema: {
			type: 'object',
			properties: { title: { type: 'string', description: 'The direction in a few words, such as "direction one - soft gradients with grain".' }, refs: list('The ids from search_refs, 23 at most.'), template },
			required: ['title', 'refs'],
			additionalProperties: false,
		},
		annotations: { readOnlyHint: false, destructiveHint: false },
	},
	{
		name: 'change_moodboard',
		title: 'Change a moodboard',
		description: 'Change the title or template, add or remove designs, or swap two places by their numbers in the picture.',
		inputSchema: {
			type: 'object',
			properties: {
				id,
				title: { type: 'string' },
				template,
				add: list('Ids of designs to add.'),
				remove: list('Ids of designs to take off.'),
				swap: { type: 'array', items: { type: 'integer', minimum: 1 }, minItems: 2, maxItems: 2, description: 'The numbers of two places.' },
			},
			required: ['id'],
			additionalProperties: false,
		},
		annotations: { readOnlyHint: false, destructiveHint: true },
	},
	{
		name: 'open_moodboard',
		title: 'Open a moodboard',
		description: 'One moodboard as a picture, with the design at each number.',
		inputSchema: { type: 'object', properties: { id }, required: ['id'], additionalProperties: false },
		annotations: { readOnlyHint: true },
	},
];

function idsOf(args: Arguments, name: string): string[] {
	const given = args[name] ?? [];
	if (!Array.isArray(given) || !given.every((ref) => typeof ref === 'string')) throw new BadArgument(`"${name}" must be a list of ids.`);
	if (given.some((ref) => ref.includes('\0'))) throw new BadArgument(`"${name}" has a character that cannot be used.`);
	if (given.length > MOST_DESIGNS) throw new BadArgument(`"${name}" can have at most ${MOST_DESIGNS} ids.`);
	return given;
}

function templateOf(args: Arguments): TemplateKey | undefined {
	const { template: asked } = args;
	if (asked === undefined || asked === null) return undefined;
	if (!isTemplate(asked)) throw new BadArgument(`There is no template "${asked}". Choose from: ${templateKeys.join(', ')}.`);
	return asked;
}

function swapOf(args: Arguments): [number, number] | undefined {
	const { swap } = args;
	if (swap === undefined || swap === null) return undefined;
	if (!Array.isArray(swap) || swap.length !== 2 || !swap.every(Number.isInteger)) throw new BadArgument('"swap" must be the numbers of two places.');
	return [swap[0] - 1, swap[1] - 1];
}

async function boardFor(args: Arguments): Promise<Board> {
	const asked = textOf(args, 'id') ?? '';
	const board = await openBoard(asked);
	if (!board) throw new BadArgument(`There is no moodboard with the id "${asked}".`);
	return board;
}

async function show(board: Board, origin: string): Promise<ToolAnswer> {
	const lines = board.tiles.flatMap((tile, at) => {
		if (!tile) return [];
		return [`${at + 1}. ${isDesign(tile) ? `${board.designs[tile.ref].title} (id ${tile.ref})` : `Colour ${tile.colour}`}`];
	});
	const words = [`"${board.title}" (id ${board.id}), template ${board.template}. People see it here: ${origin}/boards/${board.id}`, ...lines];
	return { content: [text(words.join('\n')), image({ bytes: await boardPicture(board, (ref) => pictureOf(ref, 'small')), mimeType: 'image/jpeg' })] };
}

async function make(args: Arguments, { keyId, origin }: Caller): Promise<ToolAnswer> {
	refuseUnknown(args, ['title', 'refs', 'template']);
	const refs = idsOf(args, 'refs');
	if (!refs.length) throw new BadArgument('"refs" needs the ids of the designs, from search_refs.');
	const made = await makeBoard({ title: textOf(args, 'title') ?? '', refs, template: templateOf(args) }, { keyId });
	if ('problem' in made) throw new BadArgument(made.problem);
	return show((await openBoard(made.id))!, origin);
}

async function change(args: Arguments, { origin }: Caller): Promise<ToolAnswer> {
	refuseUnknown(args, ['id', 'title', 'template', 'add', 'remove', 'swap']);
	const board = await boardFor(args);
	const [remove, asked, swap] = [idsOf(args, 'remove'), templateOf(args), swapOf(args)];
	const kept = { ...board, tiles: board.tiles.map((tile) => (isDesign(tile) && remove.includes(tile.ref) ? null : tile)) };
	const added = await withDesigns(sql(), kept, idsOf(args, 'add'));
	if ('problem' in added) throw new BadArgument(added.problem);
	let next = added;
	if (asked && asked !== next.template) {
		const layout = withTemplate(next, asked, next.designs);
		if (!layout) throw new BadArgument(`The template "${asked}" is too small for this moodboard.`);
		next = { ...next, ...layout };
	}
	if (swap) {
		if (next.template !== board.template) throw new BadArgument('"swap" uses the numbers of the old layout, and this change moves every design. Change the layout first, then swap.');
		if (!swap.every((at) => at in next.tiles)) throw new BadArgument(`"swap" needs numbers from 1 to ${next.tiles.length}.`);
		next = { ...next, tiles: swapTiles(next.tiles, ...swap) };
	}
	const saved = await saveBoard(board.id, { ...next, title: textOf(args, 'title') ?? board.title });
	if ('problem' in saved) throw new BadArgument(saved.problem);
	if ('isStale' in saved) throw new BadArgument('Someone changed this moodboard at the same time. Open it and try again.');
	return show((await openBoard(board.id))!, origin);
}

const open = async (args: Arguments, { origin }: Caller): Promise<ToolAnswer> => show(await boardFor(args), origin);

export const BOARD_CALLS = { make_moodboard: make, change_moodboard: change, open_moodboard: open };
