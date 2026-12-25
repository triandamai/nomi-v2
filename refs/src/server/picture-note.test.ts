import { describe, expect, it } from 'vitest';
import { readPictureNote } from './picture-note';

const answer = {
	readable: 'yes',
	uses: ['take-orders', 'pay'],
	layout: 'The order fills the left 40%, the products the right 60%.',
	type: 'Small sans-serif, bold only for the total.',
	colour: 'Green for groups and pay, red for cancel.',
	space: 'Thin gaps, square corners.',
	lesson: 'Order, total and pay sit in one line beside the products.',
};
const read = (changes: Record<string, unknown> = {}) => readPictureNote(JSON.stringify({ ...answer, ...changes }));

describe('readPictureNote', () => {
	it('turns an answer into one note a person can read and correct', () => {
		expect(read()).toEqual({
			readable: 'yes',
			uses: ['take-orders', 'pay'],
			note: [
				'Layout: The order fills the left 40%, the products the right 60%.',
				'Type: Small sans-serif, bold only for the total.',
				'Colour: Green for groups and pay, red for cancel.',
				'Space: Thin gaps, square corners.',
				'Worth learning: Order, total and pay sit in one line beside the products.',
			].join('\n'),
		});
	});

	it('takes an answer that comes in a code block', () => {
		expect(readPictureNote(`\`\`\`json\n${JSON.stringify(answer)}\n\`\`\``)).toMatchObject({ readable: 'yes' });
	});

	it('keeps a design without a readable screen, with no note', () => {
		expect(read({ readable: 'no', uses: [], layout: '', type: '', colour: '', space: '', lesson: '' })).toEqual({ readable: 'no', uses: [], note: '' });
	});

	it.each([
		['numbers instead of names', { uses: [1, 2] }, '"uses"'],
		['a use that does not exist', { uses: ['cashier'] }, 'take-orders'],
		['no use at all', { uses: [] }, '"uses"'],
		['more uses than two', { uses: ['pay', 'read', 'book'] }, '"uses"'],
		['a missing part', { colour: undefined }, '"colour"'],
		['an empty part', { space: ' ' }, '"space"'],
		['a part that never ends', { layout: 'left '.repeat(200) }, '"layout"'],
		['another word for readable', { readable: 'maybe' }, '"readable"'],
	])('says what is wrong with %s', (_, changes, problem) => {
		expect(read(changes)).toEqual({ problem: expect.stringContaining(problem) });
	});

	it('says so when the answer is not JSON', () => {
		expect(readPictureNote('Here is the design:')).toEqual({ problem: expect.stringContaining('JSON') });
	});
});
