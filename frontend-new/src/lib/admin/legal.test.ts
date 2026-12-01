import { describe, expect, it } from 'vitest';
import { documentFromForm, nextVersion, versionFromForm } from './legal';

const form = (fields: Record<string, string>) => {
	const data = new FormData();
	for (const [key, value] of Object.entries(fields)) data.set(key, value);
	return data;
};

describe('Admin › Legal forms', () => {
	it('reads a version with both languages', () => {
		const read = versionFromForm(form({ version: '2.0', effective_at: '2027-03-01', material: 'on', id_title: ' Kebijakan Privasi ', id_summary: 'Ringkas', id_body: '## 1', en_title: 'Privacy Policy', en_summary: '', en_body: '## 1' }));
		expect(read).toEqual({ ok: true, input: { version: '2.0', effective_at: '2027-03-01', material: true, id: { title: 'Kebijakan Privasi', summary: 'Ringkas', body_md: '## 1' }, en: { title: 'Privacy Policy', summary: '', body_md: '## 1' } } });
	});

	it('leaves English out when it’s empty, and the date when there’s none', () => {
		const read = versionFromForm(form({ version: '1.1', id_title: 'Syarat', id_body: 'Isi', en_title: '', en_body: '' }));
		expect(read).toMatchObject({ ok: true, input: { effective_at: null, material: false, en: null } });
	});

	it('refuses what the backend would: no Indonesian text, half an English one, a bad version or date', () => {
		expect(versionFromForm(form({ version: '1.0', id_title: '', id_body: 'Isi' })).ok).toBe(false);
		expect(versionFromForm(form({ version: '1.0', id_title: 'A', id_body: 'B', en_title: 'Only a title' })).ok).toBe(false);
		expect(versionFromForm(form({ version: 'v1', id_title: 'A', id_body: 'B' })).ok).toBe(false);
		expect(versionFromForm(form({ version: '1.0', effective_at: '1 March', id_title: 'A', id_body: 'B' })).ok).toBe(false);
	});

	it('reads a document: its address, order and consent key', () => {
		expect(documentFromForm(form({ slug: 'keamanan', sort: '10', consent_key: '' }))).toEqual({ ok: true, input: { slug: 'keamanan', sort: 10, consent_key: null } });
		expect(documentFromForm(form({ slug: 'privasi', sort: '', consent_key: 'privacy' }))).toEqual({ ok: true, input: { slug: 'privasi', sort: 0, consent_key: 'privacy' } });
		expect(documentFromForm(form({ slug: 'Not OK', sort: '1' })).ok).toBe(false);
		expect(documentFromForm(form({ slug: 'ok', sort: 'two' })).ok).toBe(false);
	});

	it('suggests the next version: a fix moves the minor number, a material change the major', () => {
		expect(nextVersion(['1.0'], false)).toBe('1.1');
		expect(nextVersion(['1.0', '1.1'], true)).toBe('2.0');
		expect(nextVersion(['1.9', '1.10'], false)).toBe('1.11');
		expect(nextVersion([], false)).toBe('1.0');
		expect(nextVersion(['2'], false)).toBe('2.1');
	});
});
