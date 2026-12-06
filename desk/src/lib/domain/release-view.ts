import { nativeTagFor, parseVersion, type Environment } from './semver';
import type { BranchInfo, NativeBuildType, Release, ReleaseCategory } from './types';

const BYTES_PER_UNIT = 1024;
const SIZE_UNITS = ['B', 'KB', 'MB', 'GB'];
const WORKFLOW: Record<Release['environment'], string> = { staging: 'Staging', production: 'Release' };
const NATIVE_WORKFLOW = 'Native Release';

export const CATEGORY_OPTIONS: { value: ReleaseCategory; label: string }[] = [
	{ value: 'platform', label: 'Platform' },
	{ value: 'native', label: 'Native app' },
];

export const BUILD_TYPE_OPTIONS: { value: NativeBuildType; label: string }[] = [
	{ value: 'release', label: 'Release' },
	{ value: 'debug', label: 'Debug' },
];

export const NATIVE_EMPTY_COPY = 'No native releases yet.';
export const PLATFORM_EMPTY_COPY = 'Nothing released from desk yet.';

export const categoryLabel = (category: ReleaseCategory): string => (category === 'native' ? 'Native app' : 'Platform');

export const buildTypeLabel = (buildType: NativeBuildType): string => (buildType === 'debug' ? 'Debug' : 'Release');

export const emptyCopy = (category: ReleaseCategory): string => (category === 'native' ? NATIVE_EMPTY_COPY : PLATFORM_EMPTY_COPY);

export const environmentOf = (kind: BranchInfo['kind']): Environment => (kind === 'staging' ? 'staging' : 'production');

export const nativeVersionsUrl = (environment: Environment): string => `/api/releases/native-versions?environment=${environment}`;

export const workflowName = (release: Pick<Release, 'category' | 'environment'>): string => (release.category === 'native' ? NATIVE_WORKFLOW : WORKFLOW[release.environment]);

export const pipelineTitle = (release: Pick<Release, 'category' | 'environment'>): string => `${workflowName(release)} pipeline`;

export const waitingCopy = (release: Pick<Release, 'category' | 'environment' | 'tag'>): string => `Looking for the ${workflowName(release)} run for ${release.tag}…`;

export const noNativeVersionsCopy = (environment: Environment, suggestions: string[]): string | null =>
	environment === 'production' && suggestions.length === 0 ? 'No native version is on staging yet. Release one to staging first.' : null;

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
