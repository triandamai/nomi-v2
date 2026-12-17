export type AnalyticsSurface = 'home' | 'chat';
export type AnalyticsViewport = 'desktop' | 'tablet' | 'mobile';

export type AnalyticsEventName =
	| 'home.view'
	| 'home.composer_submit'
	| 'home.starter_click'
	| 'home.community_click'
	| 'home.continue_click'
	| 'home.mention_select'
	| 'home.palette_open'
	| 'home.palette_select'
	| 'home.workspace_switch'
	| 'home.drawer_open'
	| 'home.custom_crew_step'
	| 'chat.open'
	| 'chat.send'
	| 'chat.stream_stop'
	| 'chat.reply_action'
	| 'chat.followup_click'
	| 'chat.group_add_crew'
	| 'chat.attachment_issue'
	| 'chat.made_file_action'
	| 'chat.share_action'
	| 'chat.error_recovery';

export type AnalyticsPropValue = string | number | boolean;
export type AnalyticsProps = Record<string, AnalyticsPropValue | null | undefined>;

export type AnalyticsEventPayload = {
	surface: AnalyticsSurface;
	event_name: AnalyticsEventName;
	viewport: AnalyticsViewport;
	session_id?: string;
	org_id?: string;
	props?: Record<string, AnalyticsPropValue>;
};

const ALLOWED_EVENTS: Record<AnalyticsEventName, AnalyticsSurface> = {
	'home.view': 'home',
	'home.composer_submit': 'home',
	'home.starter_click': 'home',
	'home.community_click': 'home',
	'home.continue_click': 'home',
	'home.mention_select': 'home',
	'home.palette_open': 'home',
	'home.palette_select': 'home',
	'home.workspace_switch': 'home',
	'home.drawer_open': 'home',
	'home.custom_crew_step': 'home',
	'chat.open': 'chat',
	'chat.send': 'chat',
	'chat.stream_stop': 'chat',
	'chat.reply_action': 'chat',
	'chat.followup_click': 'chat',
	'chat.group_add_crew': 'chat',
	'chat.attachment_issue': 'chat',
	'chat.made_file_action': 'chat',
	'chat.share_action': 'chat',
	'chat.error_recovery': 'chat',
};

const ALLOWED_PROP_KEYS = new Set([
	'theme',
	'has_active_threads',
	'mode',
	'has_files',
	'file_count',
	'has_mention',
	'used_voice',
	'model_changed',
	'reasoning',
	'len_bucket',
	'starter_key',
	'agent',
	'stack',
	'action',
	'thread_kind',
	'trigger',
	'agent_kind',
	'group',
	'zero_results',
	'target_kind',
	'step',
	'used_template',
	'source',
	'offline_queued',
	'elapsed_bucket',
	'style',
	'position',
	'members_after',
	'diagnostic',
	'resolution',
	'ext',
	'scope',
	'mask',
	'files_open',
	'kind',
]);

const ENDPOINT = '/analytics/events';
const MAX_BATCH = 20;
const FLUSH_MS = 5000;
const MAX_STRING_LEN = 64;

let queue: AnalyticsEventPayload[] = [];
let timer: ReturnType<typeof setTimeout> | null = null;
let listenersBound = false;

export function detectViewport(width?: number): AnalyticsViewport {
	const w = typeof width === 'number' ? width : typeof window !== 'undefined' ? window.innerWidth : 1280;
	if (w < 768) return 'mobile';
	if (w < 1024) return 'tablet';
	return 'desktop';
}

export function lengthBucket(length: number): 's' | 'm' | 'l' {
	if (length <= 40) return 's';
	if (length <= 200) return 'm';
	return 'l';
}

export function elapsedBucket(ms: number): 'lt2s' | '2to10s' | 'gt10s' {
	if (ms < 2000) return 'lt2s';
	if (ms <= 10000) return '2to10s';
	return 'gt10s';
}

export function sanitizeProps(raw?: AnalyticsProps): Record<string, AnalyticsPropValue> | undefined {
	if (!raw) return undefined;
	const clean: Record<string, AnalyticsPropValue> = {};
	let count = 0;
	for (const [key, value] of Object.entries(raw)) {
		if (count >= 16) break;
		if (!ALLOWED_PROP_KEYS.has(key) || value === null || value === undefined) continue;
		if (typeof value === 'boolean') {
			clean[key] = value;
			count++;
		} else if (typeof value === 'number' && Number.isFinite(value)) {
			clean[key] = value;
			count++;
		} else if (typeof value === 'string') {
			const trimmed = value.trim();
			if (trimmed.length > 0 && trimmed.length <= MAX_STRING_LEN) {
				clean[key] = trimmed;
				count++;
			}
		}
	}
	return count > 0 ? clean : undefined;
}

function isDoNotTrack(): boolean {
	if (typeof navigator === 'undefined') return false;
	return navigator.doNotTrack === '1';
}

function sendPayload(events: AnalyticsEventPayload[]): void {
	if (events.length === 0 || typeof window === 'undefined') return;
	const body = JSON.stringify({ events });
	if (typeof navigator !== 'undefined' && typeof navigator.sendBeacon === 'function') {
		try {
			const blob = new Blob([body], { type: 'application/json' });
			if (navigator.sendBeacon(ENDPOINT, blob)) return;
		} catch {
			void 0;
		}
	}
	if (typeof fetch === 'function') {
		void fetch(ENDPOINT, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body,
			keepalive: true,
		}).catch(() => undefined);
	}
}

export function flushAnalytics(): void {
	if (timer !== null) {
		clearTimeout(timer);
		timer = null;
	}
	if (queue.length === 0) return;
	const batch = queue.splice(0, MAX_BATCH);
	sendPayload(batch);
	if (queue.length > 0) {
		timer = setTimeout(flushAnalytics, FLUSH_MS);
	}
}

function bindLifecycle(): void {
	if (listenersBound || typeof window === 'undefined' || typeof document === 'undefined') return;
	listenersBound = true;
	document.addEventListener('visibilitychange', () => {
		if (document.visibilityState === 'hidden') flushAnalytics();
	});
	window.addEventListener('pagehide', () => flushAnalytics());
}

export function track(
	eventName: AnalyticsEventName,
	props?: AnalyticsProps,
	meta?: { sessionId?: string | null; orgId?: string | null; viewport?: AnalyticsViewport },
): void {
	if (typeof window === 'undefined' || isDoNotTrack()) return;
	const surface = ALLOWED_EVENTS[eventName];
	if (!surface) return;
	bindLifecycle();
	const cleanProps = sanitizeProps(props);
	const item: AnalyticsEventPayload = {
		surface,
		event_name: eventName,
		viewport: meta?.viewport ?? detectViewport(),
		...(meta?.sessionId ? { session_id: meta.sessionId } : {}),
		...(meta?.orgId ? { org_id: meta.orgId } : {}),
		...(cleanProps ? { props: cleanProps } : {}),
	};
	queue.push(item);
	if (queue.length >= MAX_BATCH) {
		flushAnalytics();
	} else if (timer === null) {
		timer = setTimeout(flushAnalytics, FLUSH_MS);
	}
}

export function _resetTrackerForTest(): void {
	if (timer !== null) {
		clearTimeout(timer);
		timer = null;
	}
	queue = [];
}
