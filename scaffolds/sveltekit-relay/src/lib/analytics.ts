export function trackEvent(name: string, path?: string): void {
	if (typeof window !== 'undefined') {
		window.__nomiAnalytics?.track(name, path);
	}
}
