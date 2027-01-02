const PANELS = {
	deployments: () => import('./DeploymentsPanel.svelte'),
	issues: () => import('./IssuesPanel.svelte'),
	domain: () => import('./DomainSeoPanel.svelte'),
	branding: () => import('./BrandingPanel.svelte'),
	seo: () => import('./SeoAuditPanel.svelte'),
	media: () => import('./FilesMediaPanel.svelte'),
	email: () => import('./EmailPanel.svelte'),
	showcase: () => import('./ShowcasePanel.svelte'),
	analytics: () => import('./AnalyticsPanel.svelte'),
	roadmap: () => import('./RoadmapPanel.svelte'),
	personalize: () => import('./PersonalizePanel.svelte'),
	skills: () => import('./SkillsPanel.svelte'),
	memory: () => import('./MemoryPanel.svelte'),
	usage: () => import('./MonitorUsagePanel.svelte'),
	database: () => import('../DatabaseStudio.svelte'),
	hosting: () => import('./HostingPanel.svelte'),
	settings: () => import('./AppMoreSettingsPanel.svelte'),
	people: () => import('./TeamSettingsPanel.svelte'),
	environment: () => import('./SecretsPanel.svelte'),
};

export type PanelName = keyof typeof PANELS;
export type PanelOf<Name extends PanelName> = Awaited<ReturnType<(typeof PANELS)[Name]>>['default'];

export const PANEL_NAMES = Object.keys(PANELS) as PanelName[];

export async function loadPanel<Name extends PanelName>(name: Name): Promise<PanelOf<Name>> {
	const module = await PANELS[name]();
	return module.default as PanelOf<Name>;
}

export const loadPanelAhead = (name: PanelName) => void loadPanel(name).catch(() => {});
