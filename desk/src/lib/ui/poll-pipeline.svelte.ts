import { pipelineDelay } from '$lib/domain/pipeline';
import type { PipelineWithAssets } from '$lib/domain/types';

const UNREACHABLE = 'Couldn’t reach desk. Check the network and try again.';

export function pollPipeline(id: number): { readonly value: PipelineWithAssets | null; readonly error: string | null; stop(): void } {
	let value = $state<PipelineWithAssets | null>(null);
	let error = $state<string | null>(null);
	let timer: ReturnType<typeof setTimeout> | undefined;
	let stopped = false;
	let inFlight = false;

	async function tick() {
		timer = undefined;
		if (stopped || inFlight || document.hidden) return;
		inFlight = true;
		try {
			const res = await fetch(`/api/releases/${id}/pipeline`);
			const json = await res.json().catch(() => ({}));
			if (stopped) return;
			if (res.ok) {
				value = json as PipelineWithAssets;
				error = null;
			} else {
				error = json.message ?? UNREACHABLE;
			}
		} catch {
			if (!stopped) error = UNREACHABLE;
		} finally {
			inFlight = false;
		}
		schedule();
	}

	function schedule() {
		if (stopped || document.hidden || timer) return;
		timer = setTimeout(tick, pipelineDelay(value));
	}

	function onVisibility() {
		if (document.hidden) {
			clearTimeout(timer);
			timer = undefined;
		} else if (!timer) {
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
