export type Version = { major: number; minor: number; patch: number };
export type ReleaseFollowUp = 'patch' | 'hotfix';
export type TagFollowUp = { kind: ReleaseFollowUp; number: number };
export type ParsedTag = { version: Version; staging: number | null; followUp?: TagFollowUp };
export type BranchKind = 'staging' | 'release';
export type Environment = 'staging' | 'production';
export type SingleApp = 'desk' | 'refs' | 'gallery';

const VERSION_PATTERN = /^(\d+)\.(\d+)\.(\d+)$/;
const TAG_PATTERN = /^v(\d+\.\d+\.\d+)(?:-staging(\d*)|\.(patch|hotfix)([1-9]\d*))?$/;
const APP_TAG_PATTERN: Record<SingleApp, RegExp> = {
	desk: /^desk-v(\d+\.\d+\.\d+)(?:-staging(\d*)|\.(patch|hotfix)([1-9]\d*))?$/,
	refs: /^refs-v(\d+\.\d+\.\d+)(?:-staging(\d*)|\.(patch|hotfix)([1-9]\d*))?$/,
	gallery: /^gallery-v(\d+\.\d+\.\d+)(?:-staging(\d*)|\.(patch|hotfix)([1-9]\d*))?$/,
};
const NATIVE_TAG_PATTERN = /^native-v(\d+\.\d+\.\d+)(?:-staging(\d+))?(?:-debug)?$/;
const NATIVE_STARTING_VERSION: Version = { major: 1, minor: 0, patch: 0 };
const NATIVE_MAX_MINOR = 99;
const NATIVE_MAX_PATCH = 99;
const NATIVE_MAX_STAGING = 98;
const NATIVE_OVERFLOW_PROBLEM = `Native versions go up to X.${NATIVE_MAX_MINOR}.${NATIVE_MAX_PATCH}, with at most ${NATIVE_MAX_STAGING} staging builds each.`;
const BRANCH_PATTERN = /^(staging|release)\/(\d+\.\d+\.\d+)$/;
const NO_VERSION: Version = { major: 0, minor: 0, patch: 0 };

export function parseVersion(s: string): Version | null {
	const match = VERSION_PATTERN.exec(s);
	if (!match) return null;
	return { major: Number(match[1]), minor: Number(match[2]), patch: Number(match[3]) };
}

export function formatVersion(v: Version): string {
	return `${v.major}.${v.minor}.${v.patch}`;
}

export function compareVersions(a: Version, b: Version): number {
	return a.major - b.major || a.minor - b.minor || a.patch - b.patch;
}

export function nextPatchVersion(v: Version): Version {
	return { major: v.major, minor: v.minor, patch: v.patch + 1 };
}

function parseVersionedTag(pattern: RegExp, name: string): ParsedTag | null {
	const match = pattern.exec(name);
	if (!match) return null;
	const version = parseVersion(match[1]);
	if (!version) return null;
	if (match[2] !== undefined) return { version, staging: Number(match[2] || 0) };
	if (match[3] && match[4]) return { version, staging: null, followUp: { kind: match[3] as ReleaseFollowUp, number: Number(match[4]) } };
	return { version, staging: null };
}

export function parseTag(name: string): ParsedTag | null {
	return parseVersionedTag(TAG_PATTERN, name);
}

export function parseAppTag(app: SingleApp, name: string): ParsedTag | null {
	return parseVersionedTag(APP_TAG_PATTERN[app], name);
}

export const parseDeskTag = (name: string): ParsedTag | null => parseAppTag('desk', name);

export function parseNativeTag(name: string): ParsedTag | null {
	const match = NATIVE_TAG_PATTERN.exec(name);
	if (!match) return null;
	const version = parseVersion(match[1]);
	if (!version) return null;
	return { version, staging: match[2] === undefined ? null : Number(match[2]) };
}

export function parseBranch(name: string): { kind: BranchKind; version: Version } | null {
	const match = BRANCH_PATTERN.exec(name);
	if (!match) return null;
	const version = parseVersion(match[2]);
	return version ? { kind: match[1] as BranchKind, version } : null;
}

export function branchName(kind: BranchKind, v: Version): string {
	return `${kind}/${formatVersion(v)}`;
}

function parsedTags(tags: string[]): ParsedTag[] {
	return tags.flatMap((tag) => parseTag(tag) ?? []);
}

function highestKnownVersion(tags: string[], branches: string[]): Version {
	const versions = [
		...parsedTags(tags).map((tag) => tag.version),
		...branches.flatMap((branch) => parseBranch(branch)?.version ?? []),
	];
	return versions.reduce((highest, v) => (compareVersions(v, highest) > 0 ? v : highest), NO_VERSION);
}

function nextTag(
	isRelease: boolean,
	prefix: string,
	parse: (name: string) => ParsedTag | null,
	v: Version,
	tags: string[],
): { tag: string; available: boolean } {
	const sameVersion = tags.flatMap((tag) => parse(tag) ?? []).filter((tag) => compareVersions(tag.version, v) === 0);
	const released = sameVersion.some((tag) => tag.staging === null);
	const release = `${prefix}${formatVersion(v)}`;
	if (isRelease) return { tag: release, available: !released };
	const highestStaging = Math.max(0, ...sameVersion.map((tag) => tag.staging ?? 0));
	return { tag: `${release}-staging${highestStaging + 1}`, available: !released };
}

export function hasProdTag(v: Version, tags: string[]): boolean {
	return tags.some((tag) => {
		const parsed = parseTag(tag);
		return parsed !== null && parsed.staging === null && compareVersions(parsed.version, v) === 0;
	});
}

export function hasAppProdTag(app: SingleApp, v: Version, tags: string[]): boolean {
	return tags.some((tag) => {
		const parsed = parseAppTag(app, tag);
		return parsed !== null && parsed.staging === null && compareVersions(parsed.version, v) === 0;
	});
}

export const hasDeskProdTag = (v: Version, tags: string[]): boolean => hasAppProdTag('desk', v, tags);

export function tagFor(kind: BranchKind, v: Version, tags: string[], followUp?: ReleaseFollowUp): { tag: string; available: boolean } {
	const sameVersion = tags.flatMap((tag) => parseTag(tag) ?? []).filter((tag) => compareVersions(tag.version, v) === 0);
	const prod = sameVersion.filter((tag) => tag.staging === null);
	const released = prod.length > 0;
	const base = `v${formatVersion(v)}`;
	if (kind === 'staging') {
		const highestStaging = Math.max(0, ...sameVersion.filter((tag) => tag.staging !== null).map((tag) => tag.staging!));
		return { tag: `${base}-staging${highestStaging + 1}`, available: !released };
	}
	if (!released) return { tag: base, available: true };
	if (!followUp) return { tag: base, available: false };
	const highest = Math.max(0, ...prod.filter((tag) => tag.followUp?.kind === followUp).map((tag) => tag.followUp!.number));
	return { tag: `${base}.${followUp}${highest + 1}`, available: true };
}

export function appTagFor(app: SingleApp, kind: BranchKind, v: Version, tags: string[], followUp?: ReleaseFollowUp): { tag: string; available: boolean } {
	const sameVersion = tags.flatMap((tag) => parseAppTag(app, tag) ?? []).filter((tag) => compareVersions(tag.version, v) === 0);
	const base = `${app}-v${formatVersion(v)}`;
	if (kind === 'staging') {
		const highestStaging = Math.max(0, ...sameVersion.filter((tag) => tag.staging !== null).map((tag) => tag.staging!));
		return { tag: `${base}-staging${highestStaging + 1}`, available: true };
	}
	const prod = sameVersion.filter((tag) => tag.staging === null);
	if (prod.length === 0) return { tag: base, available: true };
	const suffixKind = followUp ?? 'patch';
	const highest = Math.max(0, ...prod.filter((tag) => tag.followUp?.kind === suffixKind).map((tag) => tag.followUp!.number));
	return { tag: `${base}.${suffixKind}${highest + 1}`, available: true };
}

export const deskTagFor = (kind: BranchKind, v: Version, tags: string[], followUp?: ReleaseFollowUp): { tag: string; available: boolean } => appTagFor('desk', kind, v, tags, followUp);

export function nativeTagFor(
	env: Environment,
	v: Version,
	tags: string[],
	buildType: 'release' | 'debug' = 'release',
): { tag: string; available: boolean } {
	const releaseTags = tags.filter((name) => !name.endsWith('-debug'));
	const base = nextTag(env === 'production', 'native-v', parseNativeTag, v, buildType === 'release' ? releaseTags : tags);
	if (buildType === 'release') {
		if (env === 'staging') {
			const allSame = tags.flatMap((tag) => parseNativeTag(tag) ?? []).filter((tag) => compareVersions(tag.version, v) === 0);
			const highestStaging = Math.max(0, ...allSame.map((tag) => tag.staging ?? 0));
			return { tag: `native-v${formatVersion(v)}-staging${highestStaging + 1}`, available: base.available };
		}
		return base;
	}
	const debugTag = `${base.tag}-debug`;
	if (env === 'production') return { tag: debugTag, available: !tags.includes(debugTag) };
	return { tag: debugTag, available: !releaseTags.some((t) => { const p = parseNativeTag(t); return p && p.staging === null && compareVersions(p.version, v) === 0; }) };
}

const followUpRank = (followUp?: TagFollowUp): number => (!followUp ? 0 : followUp.kind === 'hotfix' ? 1 : 2);

export function compareParsedTags(a: ParsedTag, b: ParsedTag): number {
	return (
		compareVersions(a.version, b.version) ||
		(a.staging ?? 0) - (b.staging ?? 0) ||
		followUpRank(a.followUp) - followUpRank(b.followUp) ||
		(a.followUp?.number ?? 0) - (b.followUp?.number ?? 0)
	);
}

function previousIn(
	parse: (name: string) => ParsedTag | null,
	tag: string,
	tags: string[],
): string | null {
	const current = parse(tag);
	if (!current) return null;
	const sameEnvironment = tags
		.map((name) => ({ name, parsed: parse(name) }))
		.filter(
			(entry): entry is { name: string; parsed: ParsedTag } =>
				entry.parsed !== null && (entry.parsed.staging === null) === (current.staging === null),
		)
		.filter((entry) => compareParsedTags(entry.parsed, current) < 0)
		.sort((a, b) => compareParsedTags(a.parsed, b.parsed));
	return sameEnvironment.at(-1)?.name ?? null;
}

export function previousTag(tag: string, tags: string[]): string | null {
	return previousIn(parseTag, tag, tags);
}

export function previousAppTag(app: SingleApp, tag: string, tags: string[]): string | null {
	return previousIn((name) => parseAppTag(app, name), tag, tags);
}

export const previousDeskTag = (tag: string, tags: string[]): string | null => previousAppTag('desk', tag, tags);

export function previousNativeTag(tag: string, tags: string[]): string | null {
	return previousIn(parseNativeTag, tag, tags);
}

export function branchSuggestions(kind: BranchKind, tags: string[], branches: string[]): string[] {
	if (kind === 'release') {
		const staged = new Map<string, Version>();
		const released = new Set<string>();
		for (const branch of branches) {
			const parsed = parseBranch(branch);
			if (!parsed) continue;
			const key = formatVersion(parsed.version);
			if (parsed.kind === 'staging') staged.set(key, parsed.version);
			else released.add(key);
		}
		return [...staged.entries()]
			.filter(([key]) => !released.has(key))
			.map(([, version]) => version)
			.sort(compareVersions)
			.map(formatVersion);
	}
	const { major, minor, patch } = highestKnownVersion(tags, branches);
	return [
		formatVersion({ major, minor, patch: patch + 1 }),
		formatVersion({ major, minor: minor + 1, patch: 0 }),
		formatVersion({ major: major + 1, minor: 0, patch: 0 }),
	];
}

export function nativeVersionSuggestions(env: Environment, tags: string[]): string[] {
	const parsed = tags.flatMap((tag) => parseNativeTag(tag) ?? []);
	const released = new Set(parsed.filter((tag) => tag.staging === null).map((tag) => formatVersion(tag.version)));
	const staged = new Map<string, Version>();
	for (const tag of parsed) {
		const key = formatVersion(tag.version);
		if (tag.staging !== null && !released.has(key)) staged.set(key, tag.version);
	}
	const unreleased = [...staged.values()].sort(compareVersions).map(formatVersion);
	if (env === 'production') return unreleased;
	const highest = parsed.map((tag) => tag.version).sort(compareVersions).at(-1);
	const next = highest
		? [
				{ ...highest, patch: highest.patch + 1 },
				{ major: highest.major, minor: highest.minor + 1, patch: 0 },
				{ major: highest.major + 1, minor: 0, patch: 0 },
			]
		: [
				NATIVE_STARTING_VERSION,
				{ ...NATIVE_STARTING_VERSION, patch: NATIVE_STARTING_VERSION.patch + 1 },
				{ ...NATIVE_STARTING_VERSION, minor: NATIVE_STARTING_VERSION.minor + 1 },
				{ ...NATIVE_STARTING_VERSION, major: NATIVE_STARTING_VERSION.major + 1 },
			];
	return [...new Set([...unreleased, ...next.map(formatVersion)])];
}

export function nativeVersionProblem(v: Version, stagingN?: number): string | null {
	const overflow =
		v.minor > NATIVE_MAX_MINOR ||
		v.patch > NATIVE_MAX_PATCH ||
		(stagingN !== undefined && (stagingN < 1 || stagingN > NATIVE_MAX_STAGING));
	return overflow ? NATIVE_OVERFLOW_PROBLEM : null;
}
