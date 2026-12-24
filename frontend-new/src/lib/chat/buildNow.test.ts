import { describe, expect, it } from 'vitest';
import type { MessageItem } from '$lib/adapters/api';
import { buildNowText, offersBuild } from './buildNow';

const said = (sender: 'user' | 'assistant', content_blocks: unknown[] | null = null) =>
	({ id: crypto.randomUUID(), sender, content: 'Kasir warung kopi', content_blocks, agent_display_name: sender === 'user' ? null : 'Rena' }) as unknown as MessageItem;

const asked = { buildable: true, working: false, crew: ['Nomi', 'Rena', 'Koda'], messages: [said('user'), said('assistant')] };

describe('offersBuild', () => {
	it('offers the build once someone answered what the person asked for', () => {
		expect(offersBuild(asked)).toBe(true);
	});

	it('waits until the person asked for something and got an answer', () => {
		expect(offersBuild({ ...asked, messages: [] })).toBe(false);
		expect(offersBuild({ ...asked, messages: [said('assistant')] })).toBe(false);
		expect(offersBuild({ ...asked, messages: [said('user')] })).toBe(false);
	});

	it('stays away while someone works, after the first build, and when Koda is off', () => {
		expect(offersBuild({ ...asked, working: true })).toBe(false);
		expect(offersBuild({ ...asked, buildable: false })).toBe(false);
		expect(offersBuild({ ...asked, crew: ['Nomi', 'Rena'] })).toBe(false);
	});

	it('leaves a plan waiting for an answer to its own button', () => {
		const plan = said('assistant', [{ kind: 'plan', plan_id: 'p1', agent_session_id: 's1', title: 'Kasir' }]);
		expect(offersBuild({ ...asked, messages: [said('user'), plan] })).toBe(false);
		expect(offersBuild({ ...asked, messages: [said('user'), plan, said('assistant')] })).toBe(false);
		expect(offersBuild({ ...asked, messages: [said('user'), plan, said('user'), said('assistant')] })).toBe(true);
	});
});

describe('buildNowText', () => {
	it('addresses Koda, so the build goes to nobody else', () => {
		expect(buildNowText()).toMatch(/^@Koda /);
	});

	it('takes the answers given so far along', () => {
		expect(buildNowText('Siapa yang pakai? Aku')).toBe(`${buildNowText()}\nSiapa yang pakai? Aku`);
	});
});
