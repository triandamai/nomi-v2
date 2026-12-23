import { describe, expect, it } from 'vitest';
import { DEFAULT_COLUMNS, nextColumns, readColumns, rowSpan, writeColumns } from './columns';

describe('column choice', () => {
	it('starts with four on a computer and two on a phone', () => {
		expect(readColumns(undefined)).toEqual({ wide: 4, phone: 2 });
	});

	it('remembers a choice', () => {
		expect(readColumns(writeColumns({ wide: 6, phone: 1 }))).toEqual({ wide: 6, phone: 1 });
	});

	it('ignores a value that makes no sense', () => {
		for (const saved of ['', '99.2', '4', '4.9', 'a.b', '4.2.1', '-3.1']) expect(readColumns(saved)).toEqual(DEFAULT_COLUMNS);
	});

	it('goes around the choices', () => {
		const wide = [1, 2, 3, 4].reduce((seen) => [...seen, nextColumns('wide', seen.at(-1)!)], [4]);
		expect(wide).toEqual([4, 5, 6, 3, 4]);
		expect([nextColumns('phone', 2), nextColumns('phone', 1)]).toEqual([1, 2]);
	});
});

describe('rowSpan', () => {
	it('gives a taller picture more rows', () => {
		expect(rowSpan(736, 981)).toBeGreaterThan(rowSpan(1440, 900));
	});

	it('keeps very tall and very wide pictures within reason', () => {
		expect(rowSpan(400, 9000)).toBe(rowSpan(400, 800));
		expect(rowSpan(9000, 400)).toBe(rowSpan(960, 400));
	});

	it('has a size for a note without a picture', () => {
		expect(rowSpan(null, null)).toBe(rowSpan(1600, 1000));
	});
});
