import { describe, expect, it } from 'vitest';
import { isDrawing, joinBlocks, listNumbers, newBlock, splitBlocks, typedShortcut } from './learn-blocks';

const SAMPLE = `Harga paket mulai **Rp 249.000**.
Berlaku sampai 26 Jul 2026.

## Cara pakai

- Baca sekali
- Tulis draf

1. Judul
2. Tombol

- [x] Selesai
- [ ] Belum

> [!TIP]
> **Ingat:** satu tombol.
>
> Hanya satu.

> Kutipan Budi

### Contoh

\`\`\`prompt
tulis halaman untuk [produk]

- judul
\`\`\`

---

| Nama | Harga |
| --- | --- |
| Dasar | Rp 99.000 |`;

describe('learn blocks', () => {
	it('splits a page into one block per line of thought', () => {
		expect(splitBlocks(SAMPLE).map((b) => b.kind)).toEqual([
			'paragraph', 'heading', 'bullet', 'bullet', 'numbered', 'numbered', 'todo', 'todo',
			'callout', 'quote', 'subheading', 'code', 'divider', 'table',
		]);
	});

	it('writes back exactly what it read', () => {
		expect(joinBlocks(splitBlocks(SAMPLE))).toBe(SAMPLE);
	});

	it('keeps a prompt that contains its own code fence in one block', () => {
		const block = newBlock('code', 'before\n```js\nx\n```\nafter', { lang: 'prompt' });
		expect(splitBlocks(joinBlocks([block]))).toEqual([block]);
	});

	it('drops empty blocks but keeps dividers', () => {
		expect(joinBlocks([newBlock(), newBlock('bullet', ' '), newBlock('divider'), newBlock('paragraph', 'Halo')])).toBe('---\n\nHalo');
		expect(splitBlocks('')).toEqual([]);
	});

	it('keeps text when a code fence is never closed', () => {
		expect(splitBlocks('```\nhalo')).toEqual([newBlock('code', 'halo')]);
	});

	it('restarts numbering after a break', () => {
		const kinds = ['numbered', 'numbered', 'paragraph', 'numbered'] as const;
		expect(listNumbers(kinds.map((kind) => newBlock(kind, 'x')))).toEqual([1, 2, 0, 1]);
	});

	it('keeps lists inside lists and goes on counting after them', () => {
		const nested = '1. Hitung biaya\n   - Sewa Rp 2.500.000\n      - Per bulan\n   - Listrik\n2. Tentukan harga';
		const blocks = splitBlocks(nested);
		expect(blocks.map((b) => b.depth)).toEqual([0, 1, 2, 1, 0]);
		expect(listNumbers(blocks)).toEqual([1, 0, 0, 0, 2]);
		expect(joinBlocks(blocks)).toBe(nested);
	});

	it('reads pasted lists whatever width they are indented by', () => {
		expect(splitBlocks('- a\n    - b\n    - c\n- d\n\t- e').map((b) => b.depth)).toEqual([0, 1, 1, 0, 1]);
		expect(splitBlocks('- a\n  - b\n\nteks\n\n  - c').map((b) => b.depth)).toEqual([0, 1, 0, 0]);
	});

	it('numbers an inner list on its own', () => {
		expect(listNumbers(splitBlocks('1. a\n   1. b\n   2. c\n2. d\n   1. e'))).toEqual([1, 1, 2, 2, 1]);
	});

	it('starts a list at the number it was written with', () => {
		const weeks = '**Minggu 1**\n\n1. Cerita awal\n2. Daftar alat\n\n**Minggu 2**\n\n3. Tutorial\n4. Studi kasus';
		const blocks = splitBlocks(weeks);
		expect(listNumbers(blocks)).toEqual([0, 1, 2, 0, 3, 4]);
		expect(joinBlocks(blocks)).toBe(weeks);
		expect(listNumbers(splitBlocks('1. a\n1. b\n1. c'))).toEqual([1, 2, 3]);
		expect(listNumbers(splitBlocks('1. a\n2. b\n3. c').slice(1))).toEqual([1, 2]);
	});

	it('tells drawings and text tables from writing', () => {
		expect(isDrawing('┌────┐\n│ Uji │\n└────┘')).toBe(true);
		expect(isDrawing('| Paket | Harga |\n| Dasar | Rp 99.000 |')).toBe(true);
		expect(isDrawing('daftar   coba   bayar\n 100%     40%    12%')).toBe(true);
		expect(isDrawing('tulis halaman untuk [produk]\n\n1. judul\n   - maksimal 8 kata')).toBe(false);
	});

	it('turns typed marks into blocks', () => {
		expect(typedShortcut('## Judul')).toEqual({ kind: 'heading', text: 'Judul' });
		expect(typedShortcut('[] beli domain')).toEqual({ kind: 'todo', text: 'beli domain' });
		expect(typedShortcut('- ')).toEqual({ kind: 'bullet', text: '' });
		expect(typedShortcut('-5 derajat')).toBeNull();
	});
});
