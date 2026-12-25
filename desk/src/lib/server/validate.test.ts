import { describe, expect, it } from 'vitest';
import { parseDraftInput, parseIdea, parseItem, parsePost, safeUrl } from './validate';

describe('links', () => {
	it('accepts only full https links', () => {
		expect(safeUrl('https://drive.google.com/file/d/abc')).toBe('https://drive.google.com/file/d/abc');
		expect(safeUrl('  https://x.com/a  ')).toBe('https://x.com/a');
		expect(safeUrl('http://x.com')).toBeNull();
		expect(safeUrl('javascript:alert(1)')).toBeNull();
		expect(safeUrl('https://a b.com')).toBeNull();
	});
});

describe('posts', () => {
	const base = { title: 'A day with Bu Sari', account: 'personal', ownerId: 2, platform: 'Instagram', format: 'Reel', status: 'scheduled', date: '2026-12-03' };
	it('keeps a valid post', () => {
		const r = parsePost({ ...base, refs: ['https://tiktok.com/@a/video/1', ''], stats: { views: '1200', likes: 30 } });
		expect(r.ok).toBe(true);
		if (r.ok) {
			expect(r.value.refs).toEqual(['https://tiktok.com/@a/video/1']);
			expect(r.value.stats).toEqual({ views: 1200, likes: 30 });
		}
	});
	it('says what is wrong', () => {
		const r = parsePost({ ...base, title: ' ', ownerId: null, driveUrl: 'drive.google.com/x', date: '' });
		expect(r.ok).toBe(false);
		if (!r.ok) expect(Object.keys(r.errors).sort()).toEqual(['date', 'driveUrl', 'ownerId', 'title']);
	});
	it('lets a draft go without a date and @nomibuild go without an owner', () => {
		expect(parsePost({ ...base, status: 'draft', date: '' }).ok).toBe(true);
		expect(parsePost({ ...base, account: 'nomi', ownerId: null }).ok).toBe(true);
	});
	it('rejects unknown platforms and statuses', () => {
		expect(parsePost({ ...base, platform: 'Friendster' }).ok).toBe(false);
		expect(parsePost({ ...base, status: 'viral' }).ok).toBe(false);
	});
	it('drops negative or empty stats', () => {
		const r = parsePost({ ...base, stats: { views: -5, likes: '' } });
		expect(r.ok && r.value.stats).toBeNull();
	});
});

describe('ideas and plan items', () => {
	it('needs text and https references', () => {
		expect(parseIdea({ text: '' }).ok).toBe(false);
		expect(parseIdea({ text: 'POV: warung goes online', refs: ['ftp://x'] }).ok).toBe(false);
		expect(parseIdea({ text: 'POV: warung goes online', refs: ['https://tiktok.com/x'] }).ok).toBe(true);
	});
	it('checks item area and status', () => {
		expect(parseItem({ title: 'Finalize pricing', area: 'launch', status: 'todo' }).ok).toBe(true);
		expect(parseItem({ title: 'Finalize pricing', area: 'moon', status: 'todo' }).ok).toBe(false);
	});
});

describe('release drafts', () => {
	it('defaults to platform and needs only a branch', () => {
		expect(parseDraftInput({ branch: 'staging/0.1.33' })).toEqual({ ok: true, value: { category: 'platform', branch: 'staging/0.1.33' } });
		expect(parseDraftInput({ category: 'desk', branch: 'release/0.1.37' })).toEqual({ ok: true, value: { category: 'desk', branch: 'release/0.1.37' } });
		expect(parseDraftInput({ category: 'platform', branch: 'release/0.1.37', followUp: 'patch' })).toEqual({ ok: true, value: { category: 'platform', branch: 'release/0.1.37', followUp: 'patch' } });
		expect(parseDraftInput({ category: 'desk', branch: 'release/0.1.37', followUp: 'hotfix' })).toEqual({ ok: true, value: { category: 'desk', branch: 'release/0.1.37', followUp: 'hotfix' } });
		expect(parseDraftInput({ category: 'refs', branch: 'release/0.1.46' })).toEqual({ ok: true, value: { category: 'refs', branch: 'release/0.1.46' } });
		expect(parseDraftInput({ category: 'gallery', branch: 'release/0.1.46', followUp: 'patch' })).toEqual({ ok: true, value: { category: 'gallery', branch: 'release/0.1.46', followUp: 'patch' } });
		const badFollowUp = parseDraftInput({ category: 'platform', branch: 'release/0.1.37', followUp: 'minor' });
		expect(!badFollowUp.ok && badFollowUp.errors.followUp).toBe('Pick patch or hotfix.');
	});
	it('needs a version for native and defaults buildType to release', () => {
		expect(parseDraftInput({ category: 'native', branch: 'staging/0.1.33', version: '1.0.1' })).toEqual({ ok: true, value: { category: 'native', branch: 'staging/0.1.33', version: '1.0.1', buildType: 'release' } });
		expect(parseDraftInput({ category: 'native', branch: 'staging/0.1.33', version: '1.0.1', buildType: 'debug' })).toEqual({ ok: true, value: { category: 'native', branch: 'staging/0.1.33', version: '1.0.1', buildType: 'debug' } });
		const badVersion = parseDraftInput({ category: 'native', branch: 'staging/0.1.33', version: '1.0' });
		expect(!badVersion.ok && badVersion.errors.version).toBe('Use a version like 1.0.1.');
		const badType = parseDraftInput({ category: 'native', branch: 'staging/0.1.33', version: '1.0.1', buildType: 'beta' });
		expect(!badType.ok && badType.errors.buildType).toBe('Pick release or debug.');
	});
});
