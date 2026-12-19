import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { settledRefresh, whenOnline } from './settle';

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

describe('whenOnline', () => {
	it('runs the callback and returns true when online', () => {
		const run = vi.fn();
		expect(whenOnline(run, () => true)).toBe(true);
		expect(run).toHaveBeenCalledOnce();
	});

	it('skips the callback and returns false when offline', () => {
		const run = vi.fn();
		expect(whenOnline(run, () => false)).toBe(false);
		expect(run).not.toHaveBeenCalled();
	});
});

describe('settledRefresh', () => {
	it('runs once after a burst has been quiet for the wait', () => {
		const run = vi.fn();
		const refresh = settledRefresh(run, () => false, { wait: 400 });
		refresh.schedule();
		vi.advanceTimersByTime(300);
		refresh.schedule();
		vi.advanceTimersByTime(399);
		expect(run).not.toHaveBeenCalled();
		vi.advanceTimersByTime(1);
		expect(run).toHaveBeenCalledOnce();
	});

	it('waits out a navigation in flight, so the reload doesn’t cancel it', () => {
		const run = vi.fn();
		let navigating = true;
		const refresh = settledRefresh(run, () => navigating, { wait: 400, retry: 100 });
		refresh.schedule();
		vi.advanceTimersByTime(1_000);
		expect(run).not.toHaveBeenCalled();
		navigating = false;
		vi.advanceTimersByTime(100);
		expect(run).toHaveBeenCalledOnce();
	});

	it('skips running while offline and does not keep polling until rescheduled', () => {
		const run = vi.fn();
		let online = false;
		const refresh = settledRefresh(run, () => false, { wait: 400, retry: 100, online: () => online });
		refresh.schedule();
		vi.advanceTimersByTime(1_000);
		expect(run).not.toHaveBeenCalled();
		online = true;
		vi.advanceTimersByTime(1_000);
		expect(run).not.toHaveBeenCalled();
		refresh.schedule();
		vi.advanceTimersByTime(400);
		expect(run).toHaveBeenCalledOnce();
	});

	it('does nothing once cancelled', () => {
		const run = vi.fn();
		const refresh = settledRefresh(run, () => false);
		refresh.schedule();
		refresh.cancel();
		vi.advanceTimersByTime(5_000);
		expect(run).not.toHaveBeenCalled();
	});
});
