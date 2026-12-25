import { describe, expect, it } from 'vitest';
import { askForNote, type Message } from './ask-for-note';

const good = JSON.stringify({ readable: 'yes', uses: ['book'], layout: 'A calendar on the left.', type: 'Large day numbers.', colour: 'Blue marks today.', space: 'Wide gaps.', lesson: 'Full days are grey, so nobody taps them.' });
const picture = new Uint8Array([1, 2, 3]);

function answering(...answers: string[]) {
	const asked: Message[][] = [];
	const ask = async (messages: Message[]) => {
		asked.push(structuredClone(messages));
		return answers[asked.length - 1];
	};
	return { ask, asked };
}

describe('askForNote', () => {
	it('sends the picture with the question', async () => {
		const { ask, asked } = answering(good);
		expect(await askForNote(ask, picture)).toMatchObject({ uses: ['book'], readable: 'yes' });
		expect(JSON.stringify(asked[0])).toContain('data:image/webp;base64,AQID');
	});

	it('says what was wrong and asks again', async () => {
		const { ask, asked } = answering('Sure!', good.replace('"book"', '1'), good);
		expect(await askForNote(ask, picture)).toMatchObject({ uses: ['book'] });
		expect(asked).toHaveLength(3);
		expect(asked[2].slice(1)).toEqual([
			{ role: 'assistant', content: good.replace('"book"', '1') },
			{ role: 'user', content: expect.stringContaining('"uses"') },
		]);
	});

	it('gives up after three wrong answers', async () => {
		const { ask, asked } = answering('no', 'no', 'no', good);
		await expect(askForNote(ask, picture)).rejects.toThrow('JSON');
		expect(asked).toHaveLength(3);
	});
});
