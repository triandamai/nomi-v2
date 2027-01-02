import { createLiveLink, type LinkSocket, type LiveLink } from '$lib/live/link';
import { previewReady, type PreviewReadyEvent } from '$lib/adapters/build';
import type { SharedPart } from '$lib/canvas/canvas.svelte';
import type { PresentPerson } from '$lib/server/workspace';
import type { PeerPointer } from './peers';

// A project's live link (`/projects/{id}/ws`, relayed by ws-proxy) while its workspace is open
// (Flow / Build — Invite & build together TnwQT). Being connected keeps the person counted as here;
// the link carries where they are and their pointer, and hears when someone arrives, moves or
// leaves (then who's here is read again: the events don't say) and where others point.

export type Whereabouts = { view: 'preview' | 'design' | 'code' | 'terminal'; path?: string | null };

export type FocusState = {
	view: 'preview' | 'design' | 'code' | 'terminal';
	pan_x?: number;
	pan_y?: number;
	zoom?: number;
	wx?: number;
	wy?: number;
	path?: string;
	line?: number;
	device?: 'desktop' | 'phone';
	scroll_x?: number;
	scroll_y?: number;
	preview_path?: string;
	rx?: number;
	ry?: number;
	part?: SharedPart;
};

export type PeerFocus = FocusState & { name: string; at: number };

const POINTER_MS = 120;
const FOCUS_MS = 80;

export class ProjectLive {
	people = $state<PresentPerson[]>([]);
	me = $state<string | null>(null);
	pointers = $state<Record<string, PeerPointer>>({});
	focuses = $state<Record<string, PeerFocus>>({});

	#id: string;
	#openSocket: (url: string) => LinkSocket;
	#link: LiveLink | null = null;
	#where: Whereabouts | null = null;
	#lastPointer = 0;
	#lastFocus = 0;
	#reading: Promise<void> | null = null;
	#again = false;
	#deployListeners = new Set<(event: string) => void>();
	#sandboxListeners = new Set<(phase: string) => void>();
	#stepListeners = new Set<(publish: string, step: string) => void>();
	#previewListeners = new Set<(event: PreviewReadyEvent) => void>();
	#pictureListeners = new Set<(id: string) => void>();
	#followSyncListeners = new Set<() => void>();

	constructor(projectId: string, openSocket: (url: string) => LinkSocket = (url) => new WebSocket(url)) {
		this.#id = projectId;
		this.#openSocket = openSocket;
	}

	start() {
		if (this.#link) return;
		this.#link = createLiveLink(
			{
				opened: () => {
					void this.refresh();
					this.#sendWhere();
					for (const listener of this.#deployListeners) listener('');
					for (const listener of this.#sandboxListeners) listener('');
					for (const listener of this.#pictureListeners) listener('');
				},
				message: (data) => this.#handle(String(data)),
				lost: () => {},
			},
			() => this.#openSocket(`/projects/${encodeURIComponent(this.#id)}/ws`),
		);
	}

	stop() {
		this.#link?.close();
		this.#link = null;
	}

	refresh(): Promise<void> {
		if (this.#reading) {
			this.#again = true;
			return this.#reading;
		}
		this.#reading = (async () => {
			do {
				this.#again = false;
				try {
					const response = await fetch(`/projects/${encodeURIComponent(this.#id)}/presence`);
					if (response.ok) {
						const presence = (await response.json()) as { me: string; people: PresentPerson[] };
						this.me = presence.me;
						this.people = presence.people;
					}
				} catch {
				}
			} while (this.#again);
			this.#reading = null;
		})();
		return this.#reading;
	}

	onDeployChange(listener: (event: string) => void): () => void {
		this.#deployListeners.add(listener);
		return () => this.#deployListeners.delete(listener);
	}

	onPublishStep(listener: (publish: string, step: string) => void): () => void {
		this.#stepListeners.add(listener);
		return () => this.#stepListeners.delete(listener);
	}

	onSandboxChange(listener: (phase: string) => void): () => void {
		this.#sandboxListeners.add(listener);
		return () => this.#sandboxListeners.delete(listener);
	}

	onPreviewReady(listener: (event: PreviewReadyEvent) => void): () => void {
		this.#previewListeners.add(listener);
		return () => this.#previewListeners.delete(listener);
	}

	onPictureChange(listener: (id: string) => void): () => void {
		this.#pictureListeners.add(listener);
		return () => this.#pictureListeners.delete(listener);
	}

	onFollowSyncRequest(listener: () => void): () => void {
		this.#followSyncListeners.add(listener);
		return () => this.#followSyncListeners.delete(listener);
	}

	moveTo(where: Whereabouts) {
		const path = where.path ?? null;
		if (this.#where && this.#where.view === where.view && (this.#where.path ?? null) === path) return;
		this.#where = { view: where.view, path };
		this.#sendWhere();
	}

	point(view: string, x: number, y: number) {
		if (!this.people.length) return;
		const now = Date.now();
		if (now - this.#lastPointer < POINTER_MS) return;
		this.#lastPointer = now;
		const clamp = (value: number) => Math.min(1, Math.max(0, value));
		this.#link?.send(JSON.stringify({ op: 'cursor', view, x: clamp(x), y: clamp(y) }));
	}

	sendFocus(focus: FocusState, immediate = false) {
		if (!this.people.length) return;
		const now = Date.now();
		if (!immediate && now - this.#lastFocus < FOCUS_MS) return;
		this.#lastFocus = now;
		this.#link?.send(JSON.stringify({ op: 'focus', ...focus }));
	}

	requestFollowSync(targetUserId: string) {
		if (!targetUserId) return;
		this.#link?.send(JSON.stringify({ op: 'follow_sync', target_user_id: targetUserId }));
	}

	#sendWhere() {
		if (this.#where) this.#link?.send(JSON.stringify({ op: 'where', view: this.#where.view, path: this.#where.path ?? null }));
	}

	#handle(data: string) {
		let event: {
			kind?: string;
			id?: string;
			user_id?: string;
			target_user_id?: string;
			name?: string;
			x?: number;
			y?: number;
			view?: string;
			event?: string;
			phase?: string;
			publish?: string;
			step?: string;
			focus?: FocusState;
		};
		try {
			event = JSON.parse(data);
		} catch {
			return;
		}
		const answered = previewReady(event);
		if (answered) for (const listener of this.#previewListeners) listener(answered);
		if (event.kind === 'PresenceChanged' && event.user_id !== this.me) void this.refresh();
		if (event.kind === 'DeployChanged') for (const listener of this.#deployListeners) listener(typeof event.event === 'string' ? event.event : '');
		if (event.kind === 'PictureChanged') for (const listener of this.#pictureListeners) listener(typeof event.id === 'string' ? event.id : '');
		if (event.kind === 'PublishStep' && typeof event.publish === 'string' && typeof event.step === 'string') {
			for (const listener of this.#stepListeners) listener(event.publish, event.step);
		}
		if (event.kind === 'SandboxChanged') {
			const phase = typeof event.phase === 'string' ? event.phase : '';
			for (const listener of this.#sandboxListeners) listener(phase);
		}
		if (event.kind === 'Cursor' && event.user_id && event.user_id !== this.me && typeof event.x === 'number' && typeof event.y === 'number') {
			this.pointers = { ...this.pointers, [event.user_id]: { name: event.name ?? '', x: event.x, y: event.y, view: event.view ?? 'preview', at: Date.now() } };
		}
		if (event.kind === 'Focus' && event.user_id && event.user_id !== this.me && event.focus && typeof event.focus.view === 'string') {
			this.focuses = { ...this.focuses, [event.user_id]: { ...event.focus, name: event.name ?? '', at: Date.now() } };
		}
		if (event.kind === 'FollowSync' && event.target_user_id && event.target_user_id === this.me && event.user_id !== this.me) {
			for (const listener of this.#followSyncListeners) listener();
		}
	}
}
