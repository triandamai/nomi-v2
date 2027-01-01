import { CREW, type CrewId } from '$lib/ds/agents/crew';
import { routeToLivePath } from './document';
import type { FlowEdge, FlowFrame, FlowStoryRecord } from './types';

export type FlowAuthSurface = 'public' | 'both' | 'signed-in';

export interface JourneyStageSpec {
	id: string;
	step: string;
	title: string;
	subtitle: string;
	authLabel: string;
	crew: CrewId[];
	storyIds: string[];
	fallbackDomains?: string[];
}

export interface CrewHandoffNode {
	id: string;
	step: string;
	label: string;
	detail: string;
	crew: CrewId[];
	targetStoryId: string;
	stageId: string;
}

const VALID_CREW = new Set<string>(CREW.map((c) => c.id));

const PUBLIC_ONLY_STORIES = new Set<string>([
	'AUTH-01',
	'AUTH-04',
	'AUTH-08',
	'MARKET-01',
	'MARKET-02',
	'MARKET-04',
]);

const BOTH_AUTH_STORIES = new Set<string>([
	'AUTH-02',
	'AUTH-03',
	'AUTH-05',
	'CHAT-08',
	'MARKET-03',
	'SYS-01',
]);

const STORY_CREW_FALLBACK: Record<string, CrewId[]> = {
	'MARKET-01': ['nomi', 'kala', 'koda', 'rena', 'sora', 'dana'],
	'MARKET-04': ['rena', 'koda'],
	'HOME-01': ['nomi', 'rena'],
	'HOME-02': ['nomi', 'koda', 'rena', 'sora', 'dana', 'kala', 'maya', 'tara', 'raga', 'iris'],
	'HOME-05': ['nomi', 'koda', 'dana'],
	'HOME-06': ['nomi', 'koda', 'sora'],
	'CHAT-01': ['nomi', 'dana', 'supervisor'],
	'CHAT-02': ['rena', 'sora', 'koda'],
	'CHAT-03': ['dana', 'koda'],
	'CHAT-04': ['maya', 'dana'],
	'CHAT-05': ['nomi', 'dana'],
	'CHAT-06': ['dana', 'koda', 'nomi'],
	'CHAT-07': ['nomi'],
	'CHAT-08': ['dana'],
	'CHAT-09': ['dana', 'kala', 'tara', 'raga'],
	'CHAT-10': ['maya', 'sora', 'koda'],
	'CHAT-11': ['nomi', 'supervisor'],
	'BUILD-01': ['koda', 'rena'],
	'BUILD-02': ['sora', 'koda'],
	'BUILD-03': ['sora'],
	'BUILD-04': ['sora'],
	'BUILD-05': ['koda'],
	'BUILD-06': ['iris', 'koda'],
	'BUILD-07': ['koda', 'rena', 'iris'],
	'BUILD-08': ['koda'],
	'BUILD-09': ['koda', 'rena'],
	'APPS-01': ['koda', 'sora'],
	'APPS-02': ['rena', 'sora', 'koda'],
	'APPS-04': ['iris', 'koda'],
	'INBOX-01': ['tara', 'sora', 'iris', 'kala'],
	'INBOX-02': ['nomi', 'kala'],
	'SET-03': ['personality', 'nomi'],
	'SET-04': ['tara', 'raga', 'koda'],
};

export const CREW_HANDOFF_CHAIN: CrewHandoffNode[] = [
	{
		id: 'ho-entry',
		step: '01',
		label: 'Discovery & Demo',
		detail: '/welcome stashes prompt · /play runs Rena → Koda without login',
		crew: ['rena', 'koda'],
		targetStoryId: 'AUTH-01',
		stageId: 'stage-1-discovery',
	},
	{
		id: 'ho-onboard',
		step: '02',
		label: 'Signup & First-Run',
		detail: 'Google / 6-digit OTP → /first-run seeds profile memory for all crew',
		crew: ['nomi'],
		targetStoryId: 'AUTH-06',
		stageId: 'stage-2-onboarding',
	},
	{
		id: 'ho-route',
		step: '03',
		label: 'Home & Turn Router',
		detail: 'Nomi routes @mentions, files (Maya), specialists, or new builds',
		crew: ['nomi', 'maya'],
		targetStoryId: 'HOME-01',
		stageId: 'stage-3-home',
	},
	{
		id: 'ho-plan',
		step: '04',
		label: 'Clarify & Plan',
		detail: 'Rena scopes requirements → PlanReview card → Run Plan approval',
		crew: ['rena'],
		targetStoryId: 'CHAT-02',
		stageId: 'stage-4-chat',
	},
	{
		id: 'ho-design',
		step: '05',
		label: 'Visual Directions',
		detail: 'Sora crafts 3 artboards → 0-LLM design-system.json handoff (or Deck/Video)',
		crew: ['sora'],
		targetStoryId: 'BUILD-02',
		stageId: 'stage-5-build',
	},
	{
		id: 'ho-build',
		step: '06',
		label: 'Code, Relay & Inspect',
		detail: 'Koda builds files + Relay DB/Auth + preview · Iris diagnoses logs/SQL',
		crew: ['koda', 'iris'],
		targetStoryId: 'BUILD-01',
		stageId: 'stage-5-build',
	},
	{
		id: 'ho-deploy',
		step: '07',
		label: 'Publish & 1s Rollback',
		detail: 'Cloudflare Workers / Shipyard live URL + custom domain + instant rollback',
		crew: ['koda', 'rena'],
		targetStoryId: 'BUILD-07',
		stageId: 'stage-6-deploy',
	},
	{
		id: 'ho-export',
		step: '08',
		label: 'Repo & Data Export',
		detail: 'Deterministic .zip source, GitHub push, .sql dump & nomi-data.zip',
		crew: ['personality'],
		targetStoryId: 'SET-06',
		stageId: 'stage-7-export',
	},
];

export const JOURNEY_STAGES: JourneyStageSpec[] = [
	{
		id: 'stage-1-discovery',
		step: 'STAGE 01',
		title: 'Logged-Out Discovery, Waitlist & Demo Playground',
		subtitle:
			'Public marketing landing (/welcome), pre-launch waitlist quest, manifesto reader, no-login demo sandbox (Rena → Koda), public legal versions, and maintenance screen.',
		authLabel: 'Logged out',
		crew: ['rena', 'koda', 'nomi'],
		storyIds: ['AUTH-01', 'MARKET-01', 'MARKET-02', 'MARKET-04', 'MARKET-03', 'AUTH-08', 'SYS-01'],
		fallbackDomains: ['MARKET', 'SYS'],
	},
	{
		id: 'stage-2-onboarding',
		step: 'STAGE 02',
		title: 'Sign-Up, Invites & First-Run Onboarding',
		subtitle:
			'Google OAuth or 6-digit OTP verification, password recovery, workspace invite acceptance, 18+ legal consent, and 5-step first-run setup seeding profile memory for every crew member.',
		authLabel: 'Logged out → Signed in',
		crew: ['nomi'],
		storyIds: ['AUTH-02', 'AUTH-03', 'AUTH-04', 'AUTH-05', 'AUTH-07', 'AUTH-06'],
		fallbackDomains: ['AUTH'],
	},
	{
		id: 'stage-3-home',
		step: 'STAGE 03',
		title: 'Home Composer, Crew Directory & Routing',
		subtitle:
			'Single Aura prompt composer, 6-tier turn router, 1:1 & multi-crew messenger directory, ⌘K search palette, workspace switcher, and custom crew builder.',
		authLabel: 'Signed in',
		crew: ['nomi', 'rena', 'koda', 'sora', 'dana', 'kala', 'tara', 'raga'],
		storyIds: ['HOME-01', 'HOME-06', 'HOME-02', 'HOME-03', 'HOME-04', 'HOME-05'],
		fallbackDomains: ['HOME'],
	},
	{
		id: 'stage-4-chat',
		step: 'STAGE 04',
		title: 'Crew Chat, Plan Approval, Specialist Cards & Inbox',
		subtitle:
			'Live thinking & Supervisor stop, Rena PlanReview → Run Plan, Maya file & voice handling, specialist cards (Dana, Kala, Tara, Raga), public read-only chat links, and Inbox approvals.',
		authLabel: 'Signed in (+ public shares)',
		crew: ['nomi', 'rena', 'maya', 'dana', 'kala', 'tara', 'raga', 'supervisor'],
		storyIds: [
			'CHAT-01',
			'CHAT-02',
			'CHAT-03',
			'CHAT-04',
			'CHAT-05',
			'CHAT-06',
			'CHAT-07',
			'CHAT-08',
			'CHAT-09',
			'CHAT-10',
			'CHAT-11',
			'INBOX-01',
			'INBOX-02',
		],
		fallbackDomains: ['CHAT', 'INBOX'],
	},
	{
		id: 'stage-5-build',
		step: 'STAGE 05',
		title: 'Apps Hub, Sora Design & Koda Build Studios',
		subtitle:
			'Apps list & GitHub import, Sora 3-direction visual review (0-LLM design-system.json handoff) + Deck & Video studios, Koda code/Relay/sandbox workspace, multiplayer presence & queue, and Iris read-only inspector.',
		authLabel: 'Signed in',
		crew: ['rena', 'sora', 'koda', 'iris'],
		storyIds: [
			'APPS-01',
			'APPS-02',
			'APPS-03',
			'BUILD-02',
			'BUILD-01',
			'BUILD-03',
			'BUILD-04',
			'BUILD-05',
			'BUILD-06',
			'BUILD-08',
			'BUILD-09',
		],
		fallbackDomains: ['APPS', 'BUILD'],
	},
	{
		id: 'stage-6-deploy',
		step: 'STAGE 06',
		title: 'Live Deployment, Custom Domains & 1s Rollback',
		subtitle:
			'Owner/member publish governance, Cloudflare Workers for Platforms & Shipyard deployment, custom domain DNS verification, live traffic/issues telemetry, and 1-second zero-rebuild rollback.',
		authLabel: 'Signed in',
		crew: ['koda', 'rena', 'iris'],
		storyIds: ['BUILD-07', 'APPS-04'],
	},
	{
		id: 'stage-7-export',
		step: 'STAGE 07',
		title: 'Repo Export, Settings, Data Portability & Offboarding',
		subtitle:
			'Full source .zip download, GitHub repository push, .sql dump (in BUILD-07 & SET-04), BYOK models, Personality & memory editor, Rp billing, async nomi-data.zip UU PDP archive, and 30-day grace deletion.',
		authLabel: 'Signed in → Offboarding',
		crew: ['personality', 'tara', 'raga'],
		storyIds: ['SET-04', 'SET-01', 'SET-02', 'SET-03', 'SET-05', 'SET-07', 'SET-06', 'SET-08', 'SET-09'],
		fallbackDomains: ['SET'],
	},
];

export function getStoryAuthSurface(story: Pick<FlowStoryRecord, 'id' | 'routes'>): FlowAuthSurface {
	if (PUBLIC_ONLY_STORIES.has(story.id)) return 'public';
	if (BOTH_AUTH_STORIES.has(story.id)) return 'both';
	if (story.routes.every((r) => r.startsWith('/(public)') || r.startsWith('/(play)') || r === '/welcome' || r.startsWith('/legal'))) {
		return 'public';
	}
	if (story.routes.some((r) => r.startsWith('/(auth)') && !r.includes('first-run') && !r.includes('legal-consent'))) {
		return 'both';
	}
	return 'signed-in';
}

export function matchesAuthFilter(surface: FlowAuthSurface, filter: 'all' | 'public' | 'signed-in'): boolean {
	if (filter === 'all') return true;
	if (filter === 'public') return surface === 'public' || surface === 'both';
	return surface === 'signed-in' || surface === 'both';
}

export function authSurfaceBadge(surface: FlowAuthSurface): { label: string; tone: 'neutral' | 'accent' | 'violet' } {
	if (surface === 'public') return { label: 'Logged out', tone: 'neutral' };
	if (surface === 'both') return { label: 'Logged out → in', tone: 'violet' };
	return { label: 'Signed in', tone: 'accent' };
}

export function normalizeCrewIds(raw?: string[] | null): CrewId[] {
	if (!Array.isArray(raw)) return [];
	const out: CrewId[] = [];
	for (const item of raw) {
		const id = String(item || '').trim().toLowerCase();
		if (VALID_CREW.has(id) && !out.includes(id as CrewId)) {
			out.push(id as CrewId);
		}
	}
	return out;
}

export function crewDisplayName(id: CrewId): string {
	return CREW.find((c) => c.id === id)?.name ?? id;
}

export function resolveStoryCrew(story: Pick<FlowStoryRecord, 'id'>, frames: Pick<FlowFrame, 'agents'>[] = []): CrewId[] {
	const set = new Set<CrewId>();
	for (const f of frames) {
		for (const c of normalizeCrewIds(f.agents)) set.add(c);
	}
	for (const c of STORY_CREW_FALLBACK[story.id] ?? []) {
		set.add(c);
	}
	return [...set];
}

export function buildStoryFlowPrompt(
	story: FlowStoryRecord,
	frames: FlowFrame[],
	edges: FlowEdge[],
	selectedFrameId?: string | null,
): string {
	const surface = authSurfaceBadge(getStoryAuthSurface(story)).label;
	const crew = resolveStoryCrew(story, frames).map(crewDisplayName);
	const selectedFrame = selectedFrameId ? frames.find((f) => f.id === selectedFrameId) ?? null : null;
	const lines: string[] = [
		`# ${story.id} — ${story.title}`,
		`- Status: ${story.status} · Surface: ${surface}`,
		`- Routes: ${story.routes.map((r) => `${r} (${routeToLivePath(r)})`).join(', ') || '/'}`,
		`- Acting Crew: ${crew.length > 0 ? crew.join(', ') : 'Deterministic UI / No LLM turn'}`,
		story.flowPath ? `- Flow manifest: ${story.flowPath}` : '',
	].filter(Boolean);

	if (selectedFrame) {
		const frameCrew = normalizeCrewIds(selectedFrame.agents).map(crewDisplayName);
		lines.push(
			'',
			`## Focused Screen: ${selectedFrame.name}`,
			`- Frame ID: ${selectedFrame.id} (${selectedFrame.width}×${selectedFrame.height}, ${selectedFrame.viewport}, state=${selectedFrame.state})`,
			selectedFrame.liveRoute ? `- Live path: ${selectedFrame.liveRoute}` : '',
			frameCrew.length > 0 ? `- Screen Crew: ${frameCrew.join(', ')}` : '',
			selectedFrame.caption ? `- Caption: ${selectedFrame.caption}` : '',
		);
	}

	if (story.userStory) {
		lines.push('', '## User Story', story.userStory);
	}
	if (story.happyPath.length > 0) {
		lines.push('', '## Happy Path', ...story.happyPath.map((step, i) => `${i + 1}. ${step}`));
	}
	if (frames.length > 0) {
		lines.push(
			'',
			'## Flow Screens & Transitions',
			...frames.map((f) => `- [${f.id}] ${f.name} (${f.state}, ${f.width}×${f.height})${f.caption ? ` — ${f.caption}` : ''}`),
			...edges.map((e) => `- ${e.fromFrameId} -> ${e.toFrameId} [${e.kind}]: "${e.label}"`),
		);
	}
	if (story.states.length > 0) {
		lines.push('', '## Mandatory States', ...story.states.map((s) => `- ${s.name}: ${s.behaviour}`));
	}
	if (story.components.length > 0) {
		lines.push('', '## Design System v4 Components ($lib/ui/)', ...story.components.map((c) => `- ${c}`));
	}
	return lines.filter((l) => l !== undefined).join('\n');
}
