import { describe, expect, it } from 'vitest';
import {
	detectFallbackLanguage,
	hasCodeBlocks,
	hasGenUiCodeView,
	hasSupportGenUiMeta,
	isSupportReply,
	splitCodeSegments,
	tokenizeCode,
} from './codeHighlight';

describe('codeHighlight', () => {
	it('splits prose and fenced code blocks with language and optional filename', () => {
		const reply = [
			'Use this button component:',
			'',
			'```svelte Button.svelte',
			'<Button variant="primary">Save</Button>',
			'```',
			'',
			'And pass a click handler.',
		].join('\n');

		expect(hasCodeBlocks(reply)).toBe(true);
		expect(splitCodeSegments(reply)).toEqual([
			{ kind: 'text', text: 'Use this button component:' },
			{
				kind: 'code',
				language: 'svelte',
				file: 'Button.svelte',
				code: '<Button variant="primary">Save</Button>',
			},
			{ kind: 'text', text: 'And pass a click handler.' },
		]);
	});

	it('handles unclosed trailing fences during streaming and lang:file syntax', () => {
		const streaming = '```tsx:Card.tsx\nexport function Card() {\n  return <div />';
		expect(hasCodeBlocks(streaming)).toBe(true);
		expect(splitCodeSegments(streaming)).toEqual([
			{
				kind: 'code',
				language: 'tsx',
				file: 'Card.tsx',
				code: 'export function Card() {\n  return <div />',
			},
		]);
		expect(hasCodeBlocks('Plain support answer with no fences.')).toBe(false);
	});

	it('tokenizes keywords, types, functions, strings, numbers, comments, and markup tags', () => {
		const lines = tokenizeCode(
			'const count = 42;\n// greeting\nexport function Button(label: string) { return <Card title="Hi" />; }',
			'tsx',
		);
		expect(lines).toHaveLength(3);
		expect(lines[0]).toContainEqual({ text: 'const', kind: 'keyword' });
		expect(lines[0]).toContainEqual({ text: '42', kind: 'number' });
		expect(lines[1]).toEqual([{ text: '// greeting', kind: 'comment' }]);
		expect(lines[2]).toContainEqual({ text: 'export', kind: 'keyword' });
		expect(lines[2]).toContainEqual({ text: 'Button', kind: 'type' });
		expect(lines[2]).toContainEqual({ text: 'Card', kind: 'type' });
		expect(lines[2]).toContainEqual({ text: '"Hi"', kind: 'string' });
	});

	it('identifies support replies from route context, display name, or content block metadata', () => {
		expect(isSupportReply({ agent_display_name: 'Nomi' }, { fromSupport: true })).toBe(true);
		expect(isSupportReply({ agent_display_name: 'Nomi Support' })).toBe(true);
		expect(isSupportReply({ agent_display_name: 'Koda', content_blocks: [{ kind: 'text', source: 'support' }] })).toBe(true);
		expect(isSupportReply({ agent_display_name: 'Koda', content_blocks: [{ kind: 'support_meta', gen_ui_enabled: true }] })).toBe(true);
		expect(isSupportReply({ agent_display_name: 'Koda', content_blocks: [] }, { fromSupport: false })).toBe(false);
	});

	it('detects support GenUI metadata blocks and fallback highlight languages', () => {
		expect(hasSupportGenUiMeta({ content_blocks: [{ kind: 'support_meta', gen_ui_enabled: true }] })).toBe(true);
		expect(hasSupportGenUiMeta({ content_blocks: [{ kind: 'view', view: 'code', gen_ui: true }] })).toBe(true);
		expect(hasSupportGenUiMeta({ content_blocks: [] })).toBe(false);
		expect(hasGenUiCodeView({ content_blocks: [{ kind: 'view', view: 'code', code: '{}' }] })).toBe(true);
		expect(hasGenUiCodeView({ content_blocks: [{ kind: 'support_meta', gen_ui_enabled: true }] })).toBe(false);

		expect(detectFallbackLanguage('[{"type":"Card"}]')).toBe('json');
		expect(detectFallbackLanguage('<Card>Hi</Card>')).toBe('html');
		expect(detectFallbackLanguage('Just a text reply')).toBe('markdown');
	});
});
