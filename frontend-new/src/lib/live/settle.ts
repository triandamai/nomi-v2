// A reload after live events, once they've gone quiet, and never while the app is moving to
// another page: SvelteKit's invalidate() during a navigation reloads the page being left and drops
// the navigation (a new chat from Home stayed on Home when its own "chat changed" event landed).

export type SettledRefresh = { schedule: () => void; cancel: () => void };

export const isBrowserOnline = () => typeof navigator === 'undefined' || navigator.onLine !== false;

export function whenOnline(run: () => void, online: () => boolean = isBrowserOnline): boolean {
	if (!online()) return false;
	run();
	return true;
}

export function settledRefresh(
	run: () => void,
	navigating: () => boolean,
	{ wait = 400, retry = 100, online = isBrowserOnline }: { wait?: number; retry?: number; online?: () => boolean } = {},
): SettledRefresh {
	let timer: ReturnType<typeof setTimeout> | undefined;
	const attempt = () => {
		if (!online()) {
			timer = undefined;
			return;
		}
		if (navigating()) {
			timer = setTimeout(attempt, retry);
			return;
		}
		timer = undefined;
		run();
	};
	return {
		schedule() {
			clearTimeout(timer);
			timer = setTimeout(attempt, wait);
		},
		cancel() {
			clearTimeout(timer);
			timer = undefined;
		},
	};
}
