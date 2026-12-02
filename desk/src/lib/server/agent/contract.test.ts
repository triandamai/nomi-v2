import { describe, expect, it } from 'vitest';
import { toolSchema } from './tool';
import { deskTools } from './tools';

// What the backend's LLM gateway accepts (backend/crates/nomi-server/src/routes/llm_gateway.rs):
// at most 64 tools, names of 1-64 letters, digits, _ or -, object input schemas, and only the
// fields name / description / input_schema (it rejects unknown fields).
describe('gateway contract', () => {
	const tools = deskTools({ memberId: 1, actorName: 'Mario', emit: () => {} }).map(toolSchema);

	it('sends tools the gateway accepts', () => {
		expect(tools.length).toBeLessThanOrEqual(64);
		for (const t of tools) {
			expect(Object.keys(t).sort()).toEqual(['description', 'input_schema', 'name']);
			expect(t.name).toMatch(/^[A-Za-z0-9_-]{1,64}$/);
			expect(t.input_schema).toMatchObject({ type: 'object' });
			expect(t.input_schema).not.toHaveProperty('$schema');
		}
	});

	it('describes the create_post input precisely', () => {
		const create = tools.find((t) => t.name === 'create_post')!;
		const s = create.input_schema as { properties: Record<string, { enum?: string[] }>; required: string[] };
		expect(s.required).toEqual(expect.arrayContaining(['title', 'account', 'owner', 'platform', 'date']));
		expect(s.properties.platform.enum).toEqual(['Instagram', 'TikTok', 'X', 'LinkedIn']);
	});
});
