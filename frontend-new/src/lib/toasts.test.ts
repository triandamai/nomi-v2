import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { toasts } from './toasts';

beforeEach(() => void vi.useFakeTimers());
afterEach(() => {
	toasts.clear();
	vi.useRealTimers();
});

describe('toasts', () => {
	it('lets an error go too, after longer than the rest', () => {
		toasts.show({ kind: 'error', title: 'Couldn’t switch the model' });
		vi.advanceTimersByTime(9_900);
		expect(toasts.items).toHaveLength(1);
		vi.advanceTimersByTime(200);
		expect(toasts.items).toHaveLength(0);
	});

	it('counts each toast’s own time, whatever comes after it', () => {
		toasts.show({ kind: 'error', title: 'First' });
		vi.advanceTimersByTime(8_000);
		toasts.show({ kind: 'error', title: 'Second' });
		vi.advanceTimersByTime(2_100);
		expect(toasts.items.map((toast) => toast.title)).toEqual(['Second']);
	});
});
