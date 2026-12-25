import type { SaveAnswer } from '$server/boards';
import type { Layout } from './moodboard';

export type BoardDraft = Layout & { title: string };
export type SaveStatus = { name: 'saved' | 'saving' | 'stale' } | { name: 'failed'; problem: string };

const PAUSE = 600;

export function boardSaver(version: number, send: (body: BoardDraft & { version: number }) => Promise<SaveAnswer>, report: (status: SaveStatus) => void) {
	let waiting: BoardDraft | null = null;
	let running: Promise<void> | null = null;
	let timer: ReturnType<typeof setTimeout> | undefined;
	let isStale = false;

	async function sendWaiting() {
		while (waiting) {
			const draft = waiting;
			waiting = null;
			const answer = await send({ ...draft, version }).catch(() => ({ problem: 'Couldn’t save. Check your connection.' }));
			if ('isStale' in answer) {
				isStale = true;
				return report({ name: 'stale' });
			}
			if ('problem' in answer) {
				waiting ??= draft;
				return report({ name: 'failed', problem: answer.problem });
			}
			version = answer.version;
		}
		report({ name: 'saved' });
	}

	function flush(): Promise<void> {
		clearTimeout(timer);
		if (!waiting && !running) return Promise.resolve();
		running ??= sendWaiting().finally(() => (running = null));
		return running;
	}

	function change(draft: BoardDraft) {
		if (isStale) return;
		waiting = draft;
		report({ name: 'saving' });
		clearTimeout(timer);
		timer = setTimeout(flush, PAUSE);
	}

	const hasUnsaved = () => !isStale && Boolean(waiting || running);

	return { change, flush, hasUnsaved };
}
