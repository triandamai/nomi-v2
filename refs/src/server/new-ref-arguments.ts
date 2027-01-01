import { GROUP_KEYS, GROUPS, type GroupKey } from '$refs/categories';
import { isWebAddress } from '$refs/ref-labels';
import { BadArgument, categoriesOf, refuseUnknown, textOf, type Arguments } from './mcp-arguments';
import { LONGEST } from './refs';
import type { NewRef } from './save-ref';

const LONGEST_MAKER = 80;
const LONGEST_ADDRESS = 2000;

const TEXTS = {
	title: { type: 'string', maxLength: LONGEST.title, description: 'What the design is, in English. Keep brand names.' },
	source_url: { type: 'string', description: 'The page the design comes from.' },
	picture_url: { type: 'string', description: 'The public address of the picture itself, not of its page. Leave it out to get an address you can upload a file to.' },
	maker: { type: 'string', maxLength: LONGEST_MAKER, description: 'Who made it, when you know.' },
	take: { type: 'string', maxLength: LONGEST.take, description: 'What to learn from it: one idea about proportion, type, colour or structure.' },
	skip: { type: 'string', maxLength: LONGEST.skip, description: 'What not to learn from it.' },
};

const isOne = (group: GroupKey) => group === 'kind' || group === 'folder' || group === 'subject' || group === 'character';
const schemaOf = (group: GroupKey) => {
	const description = `${GROUPS[group].label}: ${isOne(group) ? 'one key' : 'the keys that are clearly true'} from list_categories.`;
	return isOne(group) ? { type: 'string', description } : { type: 'array', items: { type: 'string' }, description };
};

export const NEW_REF_SCHEMA = {
	type: 'object',
	properties: { ...TEXTS, ...Object.fromEntries(GROUP_KEYS.map((group) => [group, schemaOf(group)])) },
	required: ['title', 'source_url', 'take', 'kind', 'styles', 'subject', 'character'],
	additionalProperties: false,
};

function needed<Value>(value: Value | undefined, name: string): Value {
	if (value === undefined) throw new BadArgument(`"${name}" is missing.`);
	return value;
}

function oneOf(args: Arguments, group: GroupKey): string {
	const [key, ...more] = needed(categoriesOf(args, group), group);
	if (more.length) throw new BadArgument(`"${group}" takes one category.`);
	return key;
}

function addressOf(args: Arguments, name: string): string | undefined {
	const address = textOf(args, name, LONGEST_ADDRESS);
	if (address !== undefined && !isWebAddress(address)) throw new BadArgument(`"${name}" is not a web address.`);
	return address;
}

export function newRefArguments(args: Arguments): NewRef {
	refuseUnknown(args, Object.keys(NEW_REF_SCHEMA.properties));
	return {
		title: needed(textOf(args, 'title', LONGEST.title), 'title'),
		sourceUrl: needed(addressOf(args, 'source_url'), 'source_url'),
		pictureUrl: addressOf(args, 'picture_url'),
		maker: textOf(args, 'maker', LONGEST_MAKER) ?? '',
		take: needed(textOf(args, 'take', LONGEST.take), 'take'),
		skip: textOf(args, 'skip', LONGEST.skip) ?? '',
		kind: oneOf(args, 'kind'),
		folder: args.folder === undefined ? '' : oneOf(args, 'folder'),
		subject: oneOf(args, 'subject'),
		character: oneOf(args, 'character'),
		styles: needed(categoriesOf(args, 'styles'), 'styles'),
		topics: categoriesOf(args, 'topics') ?? [],
		moves: categoriesOf(args, 'moves') ?? [],
		uses: categoriesOf(args, 'uses') ?? [],
	};
}
