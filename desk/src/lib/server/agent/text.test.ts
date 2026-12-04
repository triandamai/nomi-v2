import { describe, expect, it } from 'vitest';
import { checkCaption, humanize } from './text';

describe('humanize (port of ig-human)', () => {
	it('strips invisible characters and fixes typography', () => {
		const r = humanize('Warung​ kami buka — setiap hari… “gratis” ongkir');
		expect(r.text).toBe('Warung kami buka, setiap hari... "gratis" ongkir');
		expect(r.changes.some((c) => c.includes('invisible'))).toBe(true);
		expect(r.changes.some((c) => c.includes('EM DASH'))).toBe(true);
	});
	it('replaces stock words, keeping capitals and URLs', () => {
		const r = humanize('Delve into our seamless setup at https://nomi.build/delve');
		expect(r.text).not.toMatch(/\bDelve into\b/);
		expect(r.text).toMatch(/^Look at/);
		expect(r.text).toContain('https://nomi.build/delve');
	});
	it('flags structural tells instead of rewriting them', () => {
		const r = humanize("It's not just a tool, it's a team.");
		expect(r.flags.map((f) => f.id)).toContain('not-just');
		expect(r.text).toContain("It's not just");
	});
	it('leaves clean text alone', () => {
		const r = humanize('Bu Sari jual 40 porsi nasi uduk sebelum jam 9.');
		expect(r.text).toBe('Bu Sari jual 40 porsi nasi uduk sebelum jam 9.');
		expect(r.changes).toEqual([]);
	});
});

describe('checkCaption (port of ig-caption/caption.py)', () => {
	it('shows the first 125 characters the feed shows', () => {
		const long = 'A'.repeat(130);
		const r = checkCaption(long);
		expect(r.visible).toHaveLength(125);
		expect(r.truncated).toBe(true);
	});
	it('fails more than five hashtags and links in the caption', () => {
		const r = checkCaption('Warung go online.\n\n#umkm #warung #jualan #bisnis #online #viral\nhttps://nomi.build');
		const byName = Object.fromEntries(r.checks.map((c) => [c.name, c.status]));
		expect(byName.HASHTAGS).toBe('FAIL');
		expect(byName.LINKS).toBe('FAIL');
		expect(r.ready).toBe(false);
	});
	it('warns on more than one ask and on missing search terms', () => {
		const r = checkCaption('Save this and follow for more. Comment WARUNG.', ['nasi uduk']);
		const byName = Object.fromEntries(r.checks.map((c) => [c.name, c.status]));
		expect(byName['ONE ASK']).toBe('WARN');
		expect(byName['SEARCH TERMS']).toBe('WARN');
	});
	it('passes a clean caption', () => {
		const r = checkCaption('Bu Sari sold 40 plates before 9am after her warung went online. Comment WARUNG and I will send the checklist.\n\nWhat changed was one link in her bio.\n\n#umkm #warung', ['warung']);
		expect(r.ready).toBe(true);
	});
});
