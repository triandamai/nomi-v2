import { describe, expect, it } from 'vitest';
import type { RenderedMessage } from '$lib/adapters/api';
import { latestProject, opensByItself, projectLine } from './projectCard';

const msg = (id: string, blocks: unknown[] | null, extra: Partial<RenderedMessage> = {}): RenderedMessage =>
	({ id, sender: 'assistant', content: '', content_html: '', content_blocks: blocks, created_at: '2026-12-03T03:21:00Z', my_feedback: null, agent_display_name: 'Nomi', memory_count: 0, ...extra }) as RenderedMessage;
const link = (id: string, name: string, project_type?: string) => ({ kind: 'project_link', project_id: id, session_id: `s-${id}`, name, ...(project_type ? { project_type } : {}) });

describe('a project made in a chat', () => {
	it('says what it is and who is on it while it is new, then when it was started', () => {
		expect(projectLine('web', true, '2026-12-03T03:21:00Z', 'UTC')).toBe('web app · Rena is planning it');
		expect(projectLine('presentation', true, '2026-12-03T03:21:00Z', 'UTC')).toBe('presentation · Sora is making it');
		expect(projectLine('video', false, '2026-12-03T03:21:00Z', 'UTC')).toBe('video · started 03:21');
	});

	it('is the chat’s newest project, for the top bar', () => {
		const messages = [msg('m1', [link('p1', 'Bakery')]), msg('m2', null), msg('m3', [link('p2', 'Pitch deck', 'presentation')])];
		expect(latestProject(messages)).toEqual({ id: 'p2', name: 'Pitch deck', type: 'presentation', href: '/projects/p2' });
		expect(latestProject([msg('m1', null)])).toBeNull();
		expect(latestProject([msg('m1', [link('p1', 'Bakery')])])?.type).toBe('web');
	});

	it('opens by itself only when it arrives while the person is here, once', () => {
		const fresh = msg('m9', [link('p9', 'Booking page')]);
		expect(opensByItself(fresh, new Set(['m1']), new Set())).toBe('p9');
		expect(opensByItself(fresh, new Set(['m9']), new Set()), 'already there when the page loaded').toBeNull();
		expect(opensByItself(fresh, new Set(), new Set(['m9'])), 'stayed or opened already').toBeNull();
		expect(opensByItself(msg('m8', null), new Set(), new Set())).toBeNull();
		expect(opensByItself(msg('m7', [link('p7', 'x')], { sender: 'user' }), new Set(), new Set())).toBeNull();
	});
});
