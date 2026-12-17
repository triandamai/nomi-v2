import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import {
	_resetTrackerForTest,
	detectViewport,
	elapsedBucket,
	flushAnalytics,
	lengthBucket,
	sanitizeProps,
	track,
} from './track';

describe('product analytics tracker', () => {
	beforeEach(() => {
		vi.useFakeTimers();
		_resetTrackerForTest();
	});

	afterEach(() => {
		_resetTrackerForTest();
		vi.useRealTimers();
		vi.unstubAllGlobals();
	});

	it('classifies viewports, prompt length buckets, and elapsed buckets', () => {
		expect(detectViewport(390)).toBe('mobile');
		expect(detectViewport(820)).toBe('tablet');
		expect(detectViewport(1280)).toBe('desktop');

		expect(lengthBucket(12)).toBe('s');
		expect(lengthBucket(120)).toBe('m');
		expect(lengthBucket(400)).toBe('l');

		expect(elapsedBucket(800)).toBe('lt2s');
		expect(elapsedBucket(4500)).toBe('2to10s');
		expect(elapsedBucket(15000)).toBe('gt10s');
	});

	it('strips non-allowlisted PII keys and long strings from props', () => {
		const clean = sanitizeProps({
			mode: 'app',
			file_count: 2,
			has_files: true,
			prompt_text: 'secret business numbers',
			email: 'owner@warung.id',
			starter_key: 'x'.repeat(80),
		});
		expect(clean).toEqual({ mode: 'app', file_count: 2, has_files: true });
	});

	it('batches events and sends via sendBeacon on timer flush', async () => {
		const sent: Blob[] = [];
		const sendBeacon = vi.fn((_url: string, data: Blob) => {
			sent.push(data);
			return true;
		});
		vi.stubGlobal('window', {
			innerWidth: 1280,
			addEventListener: vi.fn(),
		});
		vi.stubGlobal('document', {
			visibilityState: 'visible',
			addEventListener: vi.fn(),
		});
		vi.stubGlobal('navigator', {
			doNotTrack: '0',
			sendBeacon,
		});

		track('home.view', { theme: 'dark', prompt: 'blocked' });
		track('home.starter_click', { starter_key: 'pos_qris', agent: 'koda', mode: 'app' });
		expect(sendBeacon).not.toHaveBeenCalled();

		vi.advanceTimersByTime(5000);
		expect(sendBeacon).toHaveBeenCalledTimes(1);
		const text = await sent[0].text();
		const body = JSON.parse(text) as { events: { event_name: string; props?: Record<string, unknown> }[] };
		expect(body.events).toHaveLength(2);
		expect(body.events[0].props).toEqual({ theme: 'dark' });
		expect(body.events[1].event_name).toBe('home.starter_click');
	});

	it('falls back to keepalive fetch when sendBeacon is absent and respects doNotTrack', () => {
		const fetchSpy = vi.fn().mockResolvedValue(new Response(null, { status: 204 }));
		vi.stubGlobal('window', { innerWidth: 390, addEventListener: vi.fn() });
		vi.stubGlobal('document', { visibilityState: 'visible', addEventListener: vi.fn() });
		vi.stubGlobal('navigator', { doNotTrack: '0' });
		vi.stubGlobal('fetch', fetchSpy);

		track('chat.send', { thread_kind: 'dm', used_voice: true }, { sessionId: '11111111-1111-4111-8111-111111111111' });
		flushAnalytics();
		expect(fetchSpy).toHaveBeenCalledTimes(1);

		vi.stubGlobal('navigator', { doNotTrack: '1' });
		track('home.view', { theme: 'light' });
		flushAnalytics();
		expect(fetchSpy).toHaveBeenCalledTimes(1);
	});
});
