import { describe, expect, it } from 'vitest';
import {
	composeDictationDraft,
	extractSpeechTranscript,
	mergeSpeechSegments,
	type SpeechResultListLike,
} from './voiceTranscript';

function makeResults(entries: Array<{ transcript: string; isFinal?: boolean }>): SpeechResultListLike {
	return entries.map((entry) => ({
		isFinal: entry.isFinal ?? true,
		length: 1,
		0: { transcript: entry.transcript },
	}));
}

describe('voiceTranscript', () => {
	it('deduplicates Android Chrome progressive isFinal prefix bursts into one clean phrase', () => {
		const results = makeResults([
			{ transcript: 'Hi', isFinal: true },
			{ transcript: 'Hi my', isFinal: true },
			{ transcript: 'Hi my name', isFinal: true },
			{ transcript: 'Hi my name is', isFinal: true },
			{ transcript: 'Hi my name is', isFinal: true },
			{ transcript: 'Hi my name is Mario', isFinal: true },
			{ transcript: 'Hi my name is Mario', isFinal: true },
		]);

		expect(extractSpeechTranscript(results)).toBe('Hi my name is Mario');
	});

	it('deduplicates iOS Safari final plus repeated interim results', () => {
		const results = makeResults([
			{ transcript: 'Hi my name is Mario', isFinal: true },
			{ transcript: 'Hi my name is Mario', isFinal: false },
		]);

		expect(extractSpeechTranscript(results)).toBe('Hi my name is Mario');
	});

	it('preserves capitalized and punctuated refinement over earlier lowercase interim', () => {
		const segments = ['hi my name', 'Hi, my name is Mario.'];
		expect(mergeSpeechSegments(segments)).toBe('Hi, my name is Mario.');
	});

	it('ignores stale shorter regressions emitted out of order on mobile', () => {
		const results = makeResults([
			{ transcript: 'Hi my name is Mario', isFinal: true },
			{ transcript: 'Hi my name', isFinal: false },
		]);

		expect(extractSpeechTranscript(results)).toBe('Hi my name is Mario');
	});

	it('keeps multiple distinct sentences in desktop continuous dictation', () => {
		const results = makeResults([
			{ transcript: 'My name is Mario.', isFinal: true },
			{ transcript: 'Help me build a coffee shop app', isFinal: true },
		]);

		expect(extractSpeechTranscript(results)).toBe('My name is Mario. Help me build a coffee shop app');
	});

	it('merges multi-word boundary overlaps without collapsing unrelated single words', () => {
		expect(mergeSpeechSegments(['I want to build a', 'build a coffee shop app'])).toBe(
			'I want to build a coffee shop app',
		);
		expect(mergeSpeechSegments(['I love coffee', 'coffee helps me focus'])).toBe(
			'I love coffee coffee helps me focus',
		);
	});

	it('works cleanly with Bahasa Indonesia progressive bursts', () => {
		const results = makeResults([
			{ transcript: 'Halo', isFinal: true },
			{ transcript: 'Halo nama saya', isFinal: true },
			{ transcript: 'Halo nama saya Mario', isFinal: true },
			{ transcript: 'Halo nama saya Mario', isFinal: true },
		]);

		expect(extractSpeechTranscript(results)).toBe('Halo nama saya Mario');
	});

	it('replaces against base draft snapshot so repeated onresult ticks never duplicate text', () => {
		const base = '@Dana ';
		const tick1 = composeDictationDraft(base, 'Hi');
		const tick2 = composeDictationDraft(base, 'Hi my name');
		const tick3 = composeDictationDraft(base, 'Hi my name is Mario');

		expect(tick1).toBe('@Dana Hi');
		expect(tick2).toBe('@Dana Hi my name');
		expect(tick3).toBe('@Dana Hi my name is Mario');
	});

	it('preserves base draft untouched when spoken transcript is empty', () => {
		expect(composeDictationDraft('Existing prompt', '   ')).toBe('Existing prompt');
		expect(composeDictationDraft('', 'Hi my name is Mario')).toBe('Hi my name is Mario');
	});
});
