export type Version = { major: number; minor: number; patch: number };
export type ParsedTag = { version: Version; staging: number | null };
export type BranchKind = 'staging' | 'release';

const VERSION_PATTERN = /^(\d+)\.(\d+)\.(\d+)$/;
const TAG_PATTERN = /^v(\d+\.\d+\.\d+)(?:-staging(\d*))?$/;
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

export function parseTag(name: string): ParsedTag | null {
	const match = TAG_PATTERN.exec(name);
	if (!match) return null;
	const version = parseVersion(match[1]);
	if (!version) return null;
	const isStaging = name.includes('-staging');
	return { version, staging: isStaging ? Number(match[2] || 0) : null };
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

export function tagFor(kind: BranchKind, v: Version, tags: string[]): { tag: string; available: boolean } {
	const sameVersion = parsedTags(tags).filter((tag) => compareVersions(tag.version, v) === 0);
	const released = sameVersion.some((tag) => tag.staging === null);
	const release = `v${formatVersion(v)}`;
	if (kind === 'release') return { tag: release, available: !released };
	const highestStaging = Math.max(0, ...sameVersion.map((tag) => tag.staging ?? 0));
	return { tag: `${release}-staging${highestStaging + 1}`, available: !released };
}

function tagOrder(a: ParsedTag, b: ParsedTag): number {
	return compareVersions(a.version, b.version) || (a.staging ?? 0) - (b.staging ?? 0);
}

export function previousTag(tag: string, tags: string[]): string | null {
	const current = parseTag(tag);
	if (!current) return null;
	const sameEnvironment = tags
		.map((name) => ({ name, parsed: parseTag(name) }))
		.filter(
			(entry): entry is { name: string; parsed: ParsedTag } =>
				entry.parsed !== null && (entry.parsed.staging === null) === (current.staging === null),
		)
		.filter((entry) => tagOrder(entry.parsed, current) < 0)
		.sort((a, b) => tagOrder(a.parsed, b.parsed));
	return sameEnvironment.at(-1)?.name ?? null;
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
