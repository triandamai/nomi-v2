declare global {
	namespace App {
		// interface Locals {}
	}
	interface Window {
		__nomiAnalytics?: { track: (name: string, path?: string) => void };
	}
}
export {};
