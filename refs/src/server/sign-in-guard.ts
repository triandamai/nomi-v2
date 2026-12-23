const MOST_FAILURES = 5;
const WINDOW_MS = 15 * 60_000;

type Failures = { count: number; since: number };

export function signInGuard(now: () => number = Date.now) {
	const failures = new Map<string, Failures>();
	const recent = (key: string) => {
		const found = failures.get(key);
		return found && now() - found.since < WINDOW_MS ? found : null;
	};
	const forgetOld = () => {
		for (const key of failures.keys()) if (!recent(key)) failures.delete(key);
	};
	return {
		isBlocked: (...keys: string[]) => keys.some((key) => (recent(key)?.count ?? 0) >= MOST_FAILURES),
		failed(...keys: string[]) {
			forgetOld();
			for (const key of keys) {
				const found = recent(key);
				failures.set(key, { count: (found?.count ?? 0) + 1, since: found?.since ?? now() });
			}
		},
		undo(...keys: string[]) {
			for (const key of keys) {
				const found = recent(key);
				if (found) failures.set(key, { ...found, count: Math.max(0, found.count - 1) });
			}
		},
		succeeded(...keys: string[]) {
			for (const key of keys) failures.delete(key);
		},
	};
}

export const attempts = signInGuard();

export function safeNext(next: string | null): string {
	if (!next?.startsWith('/')) return '/';
	const here = 'http://refs.invalid';
	const url = URL.canParse(next, here) ? new URL(next, here) : null;
	return url?.origin === here && !url.pathname.startsWith('//') ? `${url.pathname}${url.search}` : '/';
}
