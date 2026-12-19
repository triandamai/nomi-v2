import { nextPipelinePollMs } from '$lib/domain/pipeline';
import type { PipelineWithAssets } from '$lib/domain/types';

const UNREACHABLE = 'Couldn’t reach desk. Check the network and try again.';

export function pollPipeline(id: number): { readonly value: PipelineWithAssets | null; readonly error: string | null; stop(): void } {
	let value = $state<PipelineWithAssets | null>(null);
	let error = $state<string | null>(null);
	let timer: ReturnType<typeof setTimeout> | undefined;
	let stopped = false;
	let done = false;
	let inFlight = false;

	async function tick() {
		timer = undefined;
		if (stopped || done || inFlight || document.hidden) return;
		inFlight = true;
		let delay: number | null = null;
		try {
			const res = await fetch(`/api/releases/${id}/pipeline`);
			const json = await res.json().catch(() => ({}));
			if (stopped) return;
			if (res.ok) {
				value = json as PipelineWithAssets;
				error = null;
				delay = nextPipelinePollMs(value);
			} else {
				error = json.message ?? UNREACHABLE;
				delay = nextPipelinePollMs(value, { error: true, rateLimited: res.status === 429 || json.rateLimited === true });
			}
		} catch {
			if (!stopped) error = UNREACHABLE;
			delay = nextPipelinePollMs(value, { error: true });
		} finally {
			inFlight = false;
		}
		if (delay === null) {
			done = true;
			return;
		}
		schedule(delay);
	}

	function schedule(delayMs: number) {
		if (stopped || done || document.hidden || timer) return;
		timer = setTimeout(tick, delayMs);
	}

	function onVisibility() {
		if (document.hidden) {
			clearTimeout(timer);
			timer = undefined;
		} else if (!done && !timer) {
			tick();
		}
	}

	document.addEventListener('visibilitychange', onVisibility);
	tick();

	return {
		get value() {
			return value;
		},
		get error() {
			return error;
		},
		stop() {
			stopped = true;
			clearTimeout(timer);
			document.removeEventListener('visibilitychange', onVisibility);
		},
	};
}
