import { appTagFor, hasAppProdTag, hasProdTag, nativeTagFor, parseVersion, previousAppTag, previousTag, tagFor, type Environment, type ReleaseFollowUp, type SingleApp } from './semver';
import type { BranchInfo, NativeBuildType, Release, ReleaseCategory } from './types';

const BYTES_PER_UNIT = 1024;
const SIZE_UNITS = ['B', 'KB', 'MB', 'GB'];
const WORKFLOW: Record<Release['environment'], string> = { staging: 'Staging', production: 'Release' };
const APP_WORKFLOW: Record<Exclude<ReleaseCategory, 'platform'>, string> = { desk: 'Desk Release', native: 'Native Release', refs: 'Refs Release', gallery: 'Gallery Release' };

export const CATEGORY_OPTIONS: { value: ReleaseCategory; label: string }[] = [
	{ value: 'platform', label: 'Nomi' },
	{ value: 'desk', label: 'Desk' },
	{ value: 'native', label: 'Native app' },
	{ value: 'refs', label: 'Refs' },
	{ value: 'gallery', label: 'Gallery' },
];

export const BRANCH_KIND_OPTIONS: { value: BranchInfo['kind']; label: string }[] = [
	{ value: 'staging', label: 'Staging' },
	{ value: 'release', label: 'Release' },
];

export const asCategory = (value: string): ReleaseCategory => CATEGORY_OPTIONS.find((o) => o.value === value)?.value ?? 'platform';

export const isSingleApp = (category: ReleaseCategory): category is SingleApp => category !== 'platform' && category !== 'native';

export const hasStagingSite = (category: ReleaseCategory): boolean => !isSingleApp(category);

export const FOLLOW_UP_OPTIONS: { value: ReleaseFollowUp; label: string }[] = [
	{ value: 'patch', label: 'Patch' },
	{ value: 'hotfix', label: 'Hotfix' },
];

export const BUILD_TYPE_OPTIONS: { value: NativeBuildType; label: string }[] = [
	{ value: 'release', label: 'Release' },
	{ value: 'debug', label: 'Debug' },
];

const EMPTY_COPY: Record<ReleaseCategory, string> = {
	platform: 'No Nomi releases yet.',
	desk: 'No desk releases yet.',
	native: 'No native releases yet.',
	refs: 'No refs releases yet.',
	gallery: 'No gallery releases yet.',
};

export const categoryLabel = (category: ReleaseCategory): string => CATEGORY_OPTIONS.find((o) => o.value === category)!.label;

export const followUpLabel = (followUp: ReleaseFollowUp): string => (followUp === 'hotfix' ? 'Hotfix' : 'Patch');

export const buildTypeLabel = (buildType: NativeBuildType): string => (buildType === 'debug' ? 'Debug' : 'Release');

export const emptyCopy = (category: ReleaseCategory): string => EMPTY_COPY[category];

export const environmentOf = (kind: BranchInfo['kind']): Environment => (kind === 'staging' ? 'staging' : 'production');

export const nativeVersionsUrl = (environment: Environment): string => `/api/releases/native-versions?environment=${environment}`;

export const workflowName = (release: Pick<Release, 'category' | 'environment'>): string =>
	release.category === 'platform' ? WORKFLOW[release.environment] : APP_WORKFLOW[release.category];

export const pipelineTitle = (release: Pick<Release, 'category' | 'environment'>): string => `${workflowName(release)} pipeline`;

export const waitingCopy = (release: Pick<Release, 'category' | 'environment' | 'tag'>): string => `Looking for the ${workflowName(release)} run for ${release.tag}…`;

export const noNativeVersionsCopy = (environment: Environment, suggestions: string[]): string | null =>
	environment === 'production' && suggestions.length === 0 ? 'No native version is on staging yet. Release one to staging first.' : null;

export function needsFollowUpSelection(category: ReleaseCategory, kind: BranchInfo['kind'], version: string, tags: string[]): boolean {
	if (category === 'native' || kind !== 'release') return false;
	const parsed = parseVersion(version);
	if (!parsed) return false;
	return isSingleApp(category) ? hasAppProdTag(category, parsed, tags) : hasProdTag(parsed, tags);
}

export function platformTagPreview(kind: BranchInfo['kind'], version: string, tags: string[], followUp?: ReleaseFollowUp): string | null {
	const parsed = parseVersion(version);
	return parsed ? tagFor(kind, parsed, tags, followUp).tag : null;
}

export function platformPreviousTagPreview(kind: BranchInfo['kind'], version: string, tags: string[], followUp?: ReleaseFollowUp): string | null {
	const tag = platformTagPreview(kind, version, tags, followUp);
	return tag ? previousTag(tag, tags) : null;
}

export function appTagPreview(app: SingleApp, kind: BranchInfo['kind'], version: string, tags: string[], followUp?: ReleaseFollowUp): string | null {
	const parsed = parseVersion(version);
	return parsed ? appTagFor(app, kind, parsed, tags, followUp).tag : null;
}

export function appPreviousTagPreview(app: SingleApp, kind: BranchInfo['kind'], version: string, tags: string[], followUp?: ReleaseFollowUp): string | null {
	const tag = appTagPreview(app, kind, version, tags, followUp);
	return tag ? previousAppTag(app, tag, tags) : null;
}

export const deskTagPreview = (kind: BranchInfo['kind'], version: string, tags: string[], followUp?: ReleaseFollowUp): string | null => appTagPreview('desk', kind, version, tags, followUp);

export const deskPreviousTagPreview = (kind: BranchInfo['kind'], version: string, tags: string[], followUp?: ReleaseFollowUp): string | null =>
	appPreviousTagPreview('desk', kind, version, tags, followUp);

export function nativeTagPreview(environment: Environment, version: string, tags: string[], buildType: NativeBuildType = 'release'): string | null {
	const parsed = parseVersion(version);
	return parsed ? nativeTagFor(environment, parsed, tags, buildType).tag : null;
}

export function formatBytes(bytes: number): string {
	let value = Math.max(0, bytes);
	let unit = 0;
	while (value >= BYTES_PER_UNIT && unit < SIZE_UNITS.length - 1) {
		value /= BYTES_PER_UNIT;
		unit++;
	}
	const rounded = unit === 0 || value >= 10 ? Math.round(value) : Math.round(value * 10) / 10;
	return `${rounded} ${SIZE_UNITS[unit]}`;
}
