export type SpringState = {
	x: number;
	v: number;
};

export type SpringConfig = {
	stiffness: number;
	damping: number;
	precision?: number;
};

export const DRAG_SPRING: SpringConfig = {
	stiffness: 340,
	damping: 32,
	precision: 0.4,
};

export const BUTTON_SPRING: SpringConfig = {
	stiffness: 360,
	damping: 38,
	precision: 0.4,
};

export function applyRubberBand(x: number, min: number, max: number, factor = 0.18): number {
	if (x < min) return min;
	if (x > max) return max + (x - max) * factor;
	return x;
}

export function applySheetRubberBand(y: number, min: number, max: number, factor = 0.18): number {
	if (y < min) return min + (y - min) * factor;
	if (y > max) return max + (y - max) * factor;
	return y;
}

export function shouldOpenDrawer(x: number, width: number, velocityPxPerSec: number, wasOpen: boolean): boolean {
	if (width <= 0) return false;
	if (velocityPxPerSec > 360) return true;
	if (velocityPxPerSec < -360) return false;
	const ratio = wasOpen ? 0.62 : 0.36;
	return x >= width * ratio;
}

export function shouldExpandSheet(y: number, maxY: number, velocityPxPerSec: number, wasExpanded: boolean): boolean {
	if (maxY <= 0) return false;
	if (velocityPxPerSec < -360) return true;
	if (velocityPxPerSec > 360) return false;
	const progress = 1 - y / maxY;
	const threshold = wasExpanded ? 0.65 : 0.32;
	return progress >= threshold;
}

export function stepSpring(
	state: SpringState,
	target: number,
	dtSeconds: number,
	config: SpringConfig,
): { x: number; v: number; done: boolean } {
	const dt = Math.min(Math.max(dtSeconds, 0.001), 0.032);
	const precision = config.precision ?? 0.4;
	const displacement = state.x - target;
	const springForce = -config.stiffness * displacement;
	const dampingForce = -config.damping * state.v;
	const acceleration = springForce + dampingForce;
	const nextV = state.v + acceleration * dt;
	const nextX = state.x + nextV * dt;
	const settled = Math.abs(nextX - target) <= precision && Math.abs(nextV) <= 8;
	if (settled) {
		return { x: target, v: 0, done: true };
	}
	return { x: nextX, v: nextV, done: false };
}
