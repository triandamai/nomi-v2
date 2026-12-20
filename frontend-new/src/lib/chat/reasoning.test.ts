import { describe, expect, it } from 'vitest';
import { groupReasoning, reasoningText, type Groupable } from './reasoning';

let clock = 0;
function msg(partial: Partial<Groupable>): Groupable {
	clock += 1;
	return {
		id: `m${clock}`,
		sender: 'assistant',
		content: '',
		content_blocks: null,
		created_at: new Date(Date.UTC(2026, 9, 5, 10, 0, clock)).toISOString(),
		agent_display_name: null,
		...partial,
	};
}

describe('reasoningText', () => {
	it('reads the reasoning block and the older 🧠 form', () => {
		expect(reasoningText(msg({ content: '🧠 x', content_blocks: [{ kind: 'reasoning', text: 'from block' }] }))).toBe('from block');
		expect(reasoningText(msg({ content: '🧠 legacy step' }))).toBe('legacy step');
		expect(reasoningText(msg({ content: 'a normal reply' }))).toBeNull();
		expect(reasoningText(msg({ sender: 'user', content: '🧠 user typed this' }))).toBeNull();
	});
});

describe('groupReasoning', () => {
	it('drops the note the backend once saved for OpenAI’s hidden reasoning: it isn’t thinking', () => {
		const note = '(OpenAI used internal reasoning — its API doesn’t expose the trace; ~779 reasoning tokens spent)'.replace('’', "'");
		const user = msg({ sender: 'user', content: 'buatin pitch deck' });
		const step = msg({ content: `🧠 ${note}`, content_blocks: [{ kind: 'reasoning', text: note }], agent_display_name: 'Sora' });
		const legacy = msg({ content: `🧠 ${note}`, agent_display_name: 'Sora' });
		const reply = msg({ content: 'Siap, aku buatkan.', agent_display_name: 'Sora' });
		const items = groupReasoning([user, step, legacy, reply]);
		expect(items.map((i) => i.message.id)).toEqual([user.id, reply.id]);
		expect(items[1].reasoning).toEqual([]);
		expect(groupReasoning([user, step]).map((i) => i.message.id)).toEqual([user.id]);
	});

	it("folds thinking into the same agent's next reply", () => {
		const user = msg({ sender: 'user', content: 'plan my trip' });
		const t1 = msg({ content: '🧠 first', agent_display_name: 'Planning' });
		const t2 = msg({ content: '🧠 second', agent_display_name: 'Planning' });
		const reply = msg({ content: 'Here is the plan', agent_display_name: 'Planning' });
		const items = groupReasoning([user, t1, t2, reply]);
		expect(items.map((i) => i.message.id)).toEqual([user.id, reply.id]);
		expect(items[1].reasoning).toEqual(['first', 'second']);
		expect(items[1].thinkingSince).toBe(t1.created_at);
	});

	it("keeps one agent's thinking off another agent's reply", () => {
		const thinking = msg({ content: '🧠 money thoughts', agent_display_name: 'Money' });
		const nomi = msg({ content: 'Nomi here' });
		const items = groupReasoning([thinking, nomi]);
		expect(items[0]).toMatchObject({ message: thinking, reasoning: ['money thoughts'], thinkingOnly: true });
		expect(items[1]).toMatchObject({ message: nomi, reasoning: [] });
	});

	it('shows thinking that has no reply yet where it started', () => {
		const user = msg({ sender: 'user', content: 'hi' });
		const thinking = msg({ content: '🧠 hmm' });
		const items = groupReasoning([user, thinking]);
		expect(items.at(-1)).toMatchObject({ thinkingOnly: true, reasoning: ['hmm'] });
	});

	it('folds standalone file create, edit, and delete bubbles into the reply thinking timeline', () => {
		const user = msg({ sender: 'user', content: 'update banner' });
		const created = msg({
			agent_display_name: 'Koda',
			content_blocks: [{ kind: 'file_write', project_id: 'p1', path: 'src/Banner.svelte', content: 'a\nb\nc' }],
		});
		const edited = msg({
			agent_display_name: 'Koda',
			content_blocks: [{ kind: 'file_write', project_id: 'p1', path: 'src/App.svelte', content: 'x\ny\nz', previous_content: 'x\nold' }],
		});
		const deleted = msg({
			agent_display_name: 'Koda',
			content_blocks: [{ kind: 'file_delete', project_id: 'p1', path: 'src/Legacy.svelte', previous_content: '1\n2' }],
		});
		const reply = msg({ agent_display_name: 'Koda', content: 'Updated the banner.' });

		const items = groupReasoning([user, created, edited, deleted, reply]);
		expect(items.map((i) => i.message.id)).toEqual([user.id, reply.id]);
		expect(items[1].activities).toEqual([
			{ tool: 'Created', target: 'src/Banner.svelte', kind: 'edit', added: 3 },
			{ tool: 'Edited', target: 'src/App.svelte', kind: 'edit', added: 2, removed: 1 },
			{ tool: 'Deleted', target: 'src/Legacy.svelte', kind: 'edit', removed: 2 },
		]);
	});
});
