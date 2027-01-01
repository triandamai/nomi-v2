export class WrongRow extends Error {}

const text = (value: unknown) => typeof value === 'string' && !value.includes('\0');

const FITS = {
	text,
	texts: (value: unknown) => Array.isArray(value) && value.every(text),
	'text or nothing': (value: unknown) => value === null || text(value),
	'whole number': Number.isInteger,
};

export type Shape = Record<string, keyof typeof FITS>;

export function readRow<Row>(given: unknown, shape: Shape): Row {
	if (typeof given !== 'object' || given === null) throw new WrongRow('Each row must be an object.');
	const row = given as Record<string, unknown>;
	const wrong = Object.keys(shape).find((name) => !FITS[shape[name]](row[name]));
	if (wrong) throw new WrongRow(`${text(row.id) ? row.id : 'A row'}: "${wrong}" must be ${shape[wrong]}.`);
	return Object.fromEntries(Object.keys(shape).map((name) => [name, row[name]])) as Row;
}

export function readRows<Row>(given: unknown, shape: Shape): Row[] {
	if (!Array.isArray(given)) throw new WrongRow('Send a list of rows.');
	return given.map((row) => readRow<Row>(row, shape));
}
