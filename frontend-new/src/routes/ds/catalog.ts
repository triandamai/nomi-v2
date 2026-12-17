export type DsPageId =
	| 'intro'
	| 'mascots'
	| 'colors'
	| 'radius-shadow'
	| 'aura'
	| 'typography'
	| 'buttons'
	| 'inputs'
	| 'selection'
	| 'badges-cards'
	| 'overlays'
	| 'prompt-composer'
	| 'crew-messenger'
	| 'thinking-timeline'
	| 'model-picker'
	| 'chat-blocks'
	| 'agent-views'
	| 'build-workspace'
	| 'ops-projects'
	| 'auth-onboarding'
	| 'settings-plan'
	| 'inbox-states'
	| 'public-waitlist'
	| 'shells-mobile';

export type NavSection = {
	group: string;
	items: { id: DsPageId; label: string; tag?: string }[];
};

export const DS_NAV: NavSection[] = [
	{
		group: 'Overview',
		items: [{ id: 'intro', label: 'Introduction' }],
	},
	{
		group: 'Foundations',
		items: [
			{ id: 'mascots', label: 'Mascots' },
			{ id: 'colors', label: 'Colors' },
			{ id: 'radius-shadow', label: 'Radius & Shadow' },
			{ id: 'aura', label: 'Nomi Aura' },
			{ id: 'typography', label: 'Typography' },
		],
	},
	{
		group: 'Primitives',
		items: [
			{ id: 'buttons', label: 'Button' },
			{ id: 'inputs', label: 'Input & Form' },
			{ id: 'selection', label: 'Selection' },
			{ id: 'badges-cards', label: 'Badge & Card' },
			{ id: 'overlays', label: 'Overlays & Toast' },
		],
	},
	{
		group: 'UI Blocks',
		items: [
			{ id: 'prompt-composer', label: 'Prompt Composer' },
			{ id: 'crew-messenger', label: 'Crew Messenger' },
			{ id: 'thinking-timeline', label: 'Thinking Timeline' },
			{ id: 'model-picker', label: 'Model Picker & Files' },
			{ id: 'chat-blocks', label: 'Chat & Artifacts' },
			{ id: 'agent-views', label: 'Crew Views', tag: 'New' },
			{ id: 'build-workspace', label: 'Build Workspace' },
			{ id: 'ops-projects', label: 'Ops & Projects' },
			{ id: 'auth-onboarding', label: 'Auth & Onboarding' },
			{ id: 'settings-plan', label: 'Settings & Plan' },
			{ id: 'inbox-states', label: 'Inbox & States' },
			{ id: 'public-waitlist', label: 'Public & Waitlist' },
			{ id: 'shells-mobile', label: 'Shells & Mobile' },
		],
	},
];

export const FLAT_PAGES = DS_NAV.flatMap((section) =>
	section.items.map((item) => ({ ...item, group: section.group })),
);

export const COLOR_GROUPS = [
	{
		title: 'Surfaces',
		tokens: [
			{ name: 'Background', token: '--nv-bg' },
			{ name: 'Rail', token: '--nv-rail' },
			{ name: 'Surface', token: '--nv-surface' },
			{ name: 'Surface 2', token: '--nv-surface-2' },
			{ name: 'Hover', token: '--nv-surface-hover' },
			{ name: 'Elevated', token: '--nv-elevated' },
		],
	},
	{
		title: 'Foreground',
		tokens: [
			{ name: 'Primary', token: '--nv-text' },
			{ name: 'Secondary', token: '--nv-text-2' },
			{ name: 'Muted', token: '--nv-text-3' },
		],
	},
	{
		title: 'Accent & Semantic',
		tokens: [
			{ name: 'Nomi Emerald', token: '--nv-accent' },
			{ name: 'Accent Soft', token: '--nv-accent-soft' },
			{ name: 'Needs You', token: '--nv-warn-badge-bg' },
			{ name: 'Danger', token: '--nv-danger' },
			{ name: 'Info', token: '--nv-info' },
			{ name: 'Violet', token: '--nv-violet' },
		],
	},
	{
		title: 'Nomi Aura',
		tokens: [
			{ name: 'Sky', token: '--nv-aura-1' },
			{ name: 'Aqua', token: '--nv-aura-2' },
			{ name: 'Orchid', token: '--nv-aura-3' },
			{ name: 'Mint', token: '--nv-aura-4' },
			{ name: 'Honey', token: '--nv-aura-5' },
		],
	},
];

export const RADIUS_ITEMS = [
	{ label: 'XS', value: '6px', token: '--nv-r-xs' },
	{ label: 'SM', value: '8px', token: '--nv-r-sm' },
	{ label: 'MD', value: '10px', token: '--nv-r-md' },
	{ label: 'Panel', value: '14px', token: '--nv-r-lg' },
	{ label: 'Composer', value: '18px', token: '--nv-r-xl' },
	{ label: 'Pill', value: '999px', token: '--nv-r-pill' },
];
