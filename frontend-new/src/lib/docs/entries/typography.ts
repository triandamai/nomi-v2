import type { ComponentDoc } from '../types';

export default [
	{
		file: 'typography/Heading.svelte',
		summary: 'Section, page, or dialog heading with balanced line wrapping and tight negative tracking.',
		use: ['Page titles, dialog headings, and card titles using semantic heading levels 1 to 4.'],
		avoid: ['Body copy or descriptions: use Text or Caption.'],
		related: ['typography/Text.svelte', 'typography/Caption.svelte'],
	},
	{
		file: 'typography/Text.svelte',
		summary: 'Primary interface copy and chat prose with optional 65ch measure and tabular numbers.',
		use: ['Paragraphs, chat replies, and primary UI labels.'],
		avoid: ['Headings: use Heading. Secondary meta: use Caption. Code or paths: use Code.'],
		related: ['typography/Heading.svelte', 'typography/Caption.svelte'],
	},
	{
		file: 'typography/Caption.svelte',
		summary: 'Secondary metadata, timestamps, and helper copy kept at or above the 12px readability floor.',
		use: ['Descriptions, timestamps with tabular numbers, and field helpers.'],
		avoid: ['Primary reading copy: use Text.'],
		related: ['typography/Text.svelte'],
	},
	{
		file: 'typography/Code.svelte',
		summary: 'Inline or block monospace text reserved strictly for code, file paths, diffs, and logs.',
		use: ['Code snippets, file paths, command invocations, and raw error details.'],
		avoid: ['Timestamps, prices, or navigation labels: use Text or Caption with tabular numbers.'],
		related: ['typography/Text.svelte'],
	},
] satisfies ComponentDoc[];
