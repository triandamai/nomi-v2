import { describe, expect, it } from 'vitest';
import { readLesson } from './sora-lessons';

const lesson = { summary: 'Use tabular numerals on pricing cards.', why: 'Prices jumped on three café menus.', vertical: 'fnb', modality: 'design', lesson_kind: 'visual_qa_fix' };

describe('a lesson proposed for Sora', () => {
	it('is tidied before it is kept', () => {
		expect(readLesson({ ...lesson, summary: '  Use  tabular\n numerals. ' })).toEqual({ lesson: { ...lesson, summary: 'Use tabular numerals.', origin: '' } });
	});

	it('is about design in general unless it says otherwise', () => {
		expect(readLesson({ summary: 'Leave room around the main button.' })).toEqual({
			lesson: { summary: 'Leave room around the main button.', why: '', vertical: 'general', modality: 'design', lesson_kind: 'visual_qa_fix', origin: '' },
		});
	});

	it.each([
		['', 'Write the lesson first.'],
		['x'.repeat(281), 'Keep it under 280 characters.'],
		['See https://example.com', 'Leave out links.'],
		['Ask budi@warung.id', 'Leave out names and email addresses.'],
		['Match the Kopi Teduh menu', 'Leave out brand names.'],
		['Never write Rp next to a total', 'Leave out prices: a lesson has to fit every design.'],
		['Show Rp 25.000 in bold', 'Leave out prices: a lesson has to fit every design.'],
	])('refuses %j', (summary, problem) => {
		expect(readLesson({ ...lesson, summary })).toEqual({ problem });
	});

	it('refuses a subject, medium or kind Sora doesn’t know', () => {
		for (const wrong of [{ vertical: 'pets' }, { modality: 'audio' }, { lesson_kind: 'guess' }]) expect(readLesson({ ...lesson, ...wrong })).toHaveProperty('problem');
	});
});
