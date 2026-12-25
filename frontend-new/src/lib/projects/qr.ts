const BLOCKS: { total: number; correction: number; blocks: number }[] = [
	{ total: 26, correction: 10, blocks: 1 },
	{ total: 44, correction: 16, blocks: 1 },
	{ total: 70, correction: 26, blocks: 1 },
	{ total: 100, correction: 18, blocks: 2 },
	{ total: 134, correction: 24, blocks: 2 },
	{ total: 172, correction: 16, blocks: 4 },
];
const BYTE_MODE = 0b0100;
const MEDIUM = 0b00;

const MASKS: ((x: number, y: number) => boolean)[] = [
	(x, y) => (x + y) % 2 === 0,
	(_, y) => y % 2 === 0,
	(x) => x % 3 === 0,
	(x, y) => (x + y) % 3 === 0,
	(x, y) => (Math.floor(x / 3) + Math.floor(y / 2)) % 2 === 0,
	(x, y) => ((x * y) % 2) + ((x * y) % 3) === 0,
	(x, y) => (((x * y) % 2) + ((x * y) % 3)) % 2 === 0,
	(x, y) => (((x + y) % 2) + ((x * y) % 3)) % 2 === 0,
];

function times(a: number, b: number): number {
	let product = 0;
	for (let bit = 7; bit >= 0; bit--) {
		product = (product << 1) ^ ((product >>> 7) * 0x11d);
		product ^= ((b >>> bit) & 1) * a;
	}
	return product;
}

function divisor(degree: number): number[] {
	const result = [...Array<number>(degree - 1).fill(0), 1];
	let root = 1;
	for (let i = 0; i < degree; i++) {
		for (let j = 0; j < degree; j++) result[j] = times(result[j], root) ^ (result[j + 1] ?? 0);
		root = times(root, 2);
	}
	return result;
}

function corrections(data: number[], by: number[]): number[] {
	const rest = by.map(() => 0);
	for (const byte of data) {
		const factor = byte ^ rest.shift()!;
		rest.push(0);
		by.forEach((part, i) => (rest[i] ^= times(part, factor)));
	}
	return rest;
}

function codewords(bytes: Uint8Array, { total, correction, blocks }: (typeof BLOCKS)[number]): number[] {
	const room = total - correction * blocks;
	const bits = [...toBits(BYTE_MODE, 4), ...toBits(bytes.length, 8), ...[...bytes].flatMap((byte) => toBits(byte, 8)), 0, 0, 0, 0].slice(0, room * 8);
	while (bits.length % 8) bits.push(0);
	const data: number[] = [];
	for (let i = 0; i < bits.length; i += 8) data.push(parseInt(bits.slice(i, i + 8).join(''), 2));
	for (let pad = 0xec; data.length < room; pad ^= 0xec ^ 0x11) data.push(pad);

	const each = Math.floor(room / blocks);
	const by = divisor(correction);
	const parts = Array.from({ length: blocks }, (_, i) => data.slice(i * each, (i + 1) * each));
	const checks = parts.map((part) => corrections(part, by));
	return [...woven(parts, each), ...woven(checks, correction)];
}

const toBits = (value: number, length: number) => Array.from({ length }, (_, i) => (value >>> (length - 1 - i)) & 1);
const woven = (parts: number[][], length: number) => Array.from({ length }, (_, i) => parts.map((part) => part[i])).flat();

class Grid {
	readonly dark: boolean[][];
	readonly fixed: boolean[][];

	constructor(readonly size: number) {
		this.dark = Array.from({ length: size }, () => Array<boolean>(size).fill(false));
		this.fixed = Array.from({ length: size }, () => Array<boolean>(size).fill(false));
	}

	fix(x: number, y: number, dark: boolean) {
		if (x < 0 || y < 0 || x >= this.size || y >= this.size) return;
		this.dark[y][x] = dark;
		this.fixed[y][x] = true;
	}

	square(cx: number, cy: number, reach: number, darkAt: (ring: number) => boolean) {
		for (let y = -reach; y <= reach; y++) for (let x = -reach; x <= reach; x++) this.fix(cx + x, cy + y, darkAt(Math.max(Math.abs(x), Math.abs(y))));
	}

	patterns() {
		for (let i = 0; i < this.size; i++) {
			this.fix(6, i, i % 2 === 0);
			this.fix(i, 6, i % 2 === 0);
		}
		for (const [x, y] of [[3, 3], [this.size - 4, 3], [3, this.size - 4]]) this.square(x, y, 4, (ring) => ring !== 2 && ring !== 4);
		if (this.size > 21) this.square(this.size - 7, this.size - 7, 2, (ring) => ring !== 1);
		this.format(0);
	}

	format(mask: number) {
		const data = (MEDIUM << 3) | mask;
		let rest = data;
		for (let i = 0; i < 10; i++) rest = (rest << 1) ^ ((rest >>> 9) * 0x537);
		const bits = ((data << 10) | rest) ^ 0x5412;
		const bit = (i: number) => ((bits >>> i) & 1) === 1;
		for (let i = 0; i <= 5; i++) this.fix(8, i, bit(i));
		this.fix(8, 7, bit(6));
		this.fix(8, 8, bit(7));
		this.fix(7, 8, bit(8));
		for (let i = 9; i < 15; i++) this.fix(14 - i, 8, bit(i));
		for (let i = 0; i < 8; i++) this.fix(this.size - 1 - i, 8, bit(i));
		for (let i = 8; i < 15; i++) this.fix(8, this.size - 15 + i, bit(i));
		this.fix(8, this.size - 8, true);
	}

	fill(data: number[]) {
		let i = 0;
		for (let right = this.size - 1; right >= 1; right -= 2) {
			if (right === 6) right = 5;
			for (let step = 0; step < this.size; step++) {
				const upward = ((right + 1) & 2) === 0;
				const y = upward ? this.size - 1 - step : step;
				for (const x of [right, right - 1]) {
					if (this.fixed[y][x] || i >= data.length * 8) continue;
					this.dark[y][x] = ((data[i >>> 3] >>> (7 - (i & 7))) & 1) === 1;
					i++;
				}
			}
		}
	}

	mask(kind: number) {
		for (let y = 0; y < this.size; y++) for (let x = 0; x < this.size; x++) if (!this.fixed[y][x] && MASKS[kind](x, y)) this.dark[y][x] = !this.dark[y][x];
	}

	hardToRead(): number {
		const across = this.dark;
		const down = across.map((_, x) => across.map((row) => row[x]));
		let score = 0;
		for (const line of [...across, ...down]) {
			const text = line.map((dark) => (dark ? '1' : '0')).join('');
			for (const run of text.match(/0{5,}|1{5,}/g) ?? []) score += run.length - 2;
			for (const lookalike of ['10111010000', '00001011101']) for (let at = text.indexOf(lookalike); at >= 0; at = text.indexOf(lookalike, at + 1)) score += 40;
		}
		for (let y = 1; y < this.size; y++) for (let x = 1; x < this.size; x++) if (across[y][x] === across[y - 1][x] && across[y][x] === across[y][x - 1] && across[y][x] === across[y - 1][x - 1]) score += 3;
		const share = across.flat().filter(Boolean).length / this.size ** 2;
		return score + Math.floor(Math.abs(share * 20 - 10)) * 10;
	}
}

export function qrCode(text: string): boolean[][] | null {
	const bytes = new TextEncoder().encode(text);
	const version = BLOCKS.findIndex(({ total, correction, blocks }) => bytes.length <= total - correction * blocks - 2);
	if (version < 0) return null;
	const data = codewords(bytes, BLOCKS[version]);
	const drawn = MASKS.map((_, kind) => {
		const grid = new Grid(21 + version * 4);
		grid.patterns();
		grid.fill(data);
		grid.mask(kind);
		grid.format(kind);
		return grid;
	});
	return drawn.reduce((best, one) => (one.hardToRead() < best.hardToRead() ? one : best)).dark;
}

export function qrPath(code: boolean[][]): string {
	return code.flatMap((row, y) => row.flatMap((dark, x) => (dark ? [`M${x} ${y}h1v1h-1z`] : []))).join('');
}
