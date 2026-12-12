export type Leaf<T> = { front: T; back: T | null };

export type Side = 0 | 180;

export type Corner = 'top' | 'bottom';

export type Point = readonly [number, number];

export type Stripe = { angle: number; at: number };

export type Curl = { front: Point[]; flap: Point[]; matrix: number[]; flapStripe: Stripe; castStripe: Stripe };

const FLICK = 240;
const NUDGE = 10;
const STIFFNESS = 10;
const LIFT = 0.1;

export function bindLeaves<T>(pages: readonly T[], spread: boolean): Leaf<T>[] {
	if (!spread) return pages.map((front) => ({ front, back: null }));
	const leaves: Leaf<T>[] = [];
	for (let index = 0; index < pages.length; index += 2) leaves.push({ front: pages[index], back: pages[index + 1] ?? null });
	return leaves;
}

export function pagesInView(turned: number, spread: boolean): number[] {
	if (!spread || turned === 0) return [turned];
	return [2 * turned - 1, 2 * turned];
}

export function turnedFor(page: number, spread: boolean): number {
	return spread ? Math.ceil(page / 2) : page;
}

const clamp = (value: number, low: number, high: number) => Math.min(high, Math.max(low, value));

export function foldAngle(from: Side, grab: number, width: number, dx: number): number {
	return clamp(from - (dx / Math.max(grab + width, 1)) * 180, 0, 180);
}

export function slideAngle(from: Side, width: number, dx: number): number {
	return clamp(from - (dx / Math.max(width, 1)) * 180, 0, 180);
}

export function releaseTo(from: Side, angle: number, velocity: number): Side {
	const moved = Math.abs(angle - from) > NUDGE;
	if (moved && velocity > FLICK) return 180;
	if (moved && velocity < -FLICK) return 0;
	return angle >= 90 ? 180 : 0;
}

export function settle(angle: number, velocity: number, target: number, dt: number) {
	const offset = angle - target;
	const decay = Math.exp(-STIFFNESS * dt);
	const pull = velocity + STIFFNESS * offset;
	const next = target + (offset + pull * dt) * decay;
	const speed = (velocity - STIFFNESS * pull * dt) * decay;
	if (Math.abs(next - target) < 0.1 && Math.abs(speed) < 1) return { angle: target, velocity: 0, done: true };
	if (next > 180 || next < 0) return { angle: clamp(next, 0, 180), velocity: 0, done: false };
	return { angle: next, velocity: speed, done: false };
}

export function stripe(nx: number, ny: number, offset: number, width: number, height: number): Stripe {
	const radians = Math.atan2(nx, -ny);
	const length = Math.abs(width * Math.sin(radians)) + Math.abs(height * Math.cos(radians));
	return { angle: (radians * 180) / Math.PI, at: offset - (nx * width + ny * height) / 2 + length / 2 };
}

function keep(polygon: readonly Point[], nx: number, ny: number, offset: number): Point[] {
	const kept: Point[] = [];
	polygon.forEach((point, index) => {
		const next = polygon[(index + 1) % polygon.length];
		const here = nx * point[0] + ny * point[1] - offset;
		const there = nx * next[0] + ny * next[1] - offset;
		if (here >= 0) kept.push(point);
		if (here >= 0 !== there >= 0) {
			const share = here / (here - there);
			kept.push([point[0] + (next[0] - point[0]) * share, point[1] + (next[1] - point[1]) * share]);
		}
	});
	return kept;
}

export function curl(angle: number, width: number, height: number, corner: Corner): Curl {
	const turn = clamp(angle / 180, 0, 1);
	const page: Point[] = [
		[0, 0],
		[width, 0],
		[width, height],
		[0, height],
	];
	const edge = corner === 'bottom' ? height : 0;
	const cornerX = width * (1 - 2 * turn);
	const cornerY = edge + (corner === 'bottom' ? -1 : 1) * LIFT * height * Math.sin(Math.PI * turn);
	const span = Math.hypot(width - cornerX, edge - cornerY);
	const nx = span > 1e-6 ? (width - cornerX) / span : 1;
	const ny = span > 1e-6 ? (edge - cornerY) / span : 0;
	const offset = (nx * (width + cornerX) + ny * (edge + cornerY)) / 2;
	return {
		front: keep(page, -nx, -ny, -offset),
		flap: keep(page, nx, ny, offset).map(([x, y]): Point => [width - x, y]),
		matrix: [
			2 * nx * nx - 1,
			2 * nx * ny,
			-2 * nx * ny,
			1 - 2 * ny * ny,
			width * (1 - 2 * nx * nx) + 2 * offset * nx,
			2 * offset * ny - 2 * nx * ny * width,
		],
		flapStripe: stripe(-nx, ny, offset - nx * width, width, height),
		castStripe: stripe(nx, ny, offset, width, height),
	};
}
