import { describe, expect, it } from 'vitest';
import {
	branchName,
	branchSuggestions,
	compareVersions,
	formatVersion,
	parseBranch,
	parseTag,
	parseVersion,
	previousTag,
	tagFor,
} from './semver';

const tags = ['v0.1.9', 'v0.1.9-staging1', 'v0.1.7-staging6', 'v0.1.10-staging1', 'nightly', 'v1.0'];
const branches = ['staging/0.1.10', 'main', 'release/0.1.9'];

describe('semver', () => {
	it('parses versions', () => {
		expect(parseVersion('0.1.10')).toEqual({ major: 0, minor: 1, patch: 10 });
		expect(parseVersion('v0.1.10')).toBeNull();
		expect(parseVersion('1.0')).toBeNull();
	});

	it('formats and compares versions', () => {
		expect(formatVersion({ major: 1, minor: 2, patch: 3 })).toBe('1.2.3');
		expect(compareVersions(parseVersion('0.1.10')!, parseVersion('0.1.9')!)).toBeGreaterThan(0);
		expect(compareVersions(parseVersion('0.1.9')!, parseVersion('0.1.9')!)).toBe(0);
	});

	it('parses tags', () => {
		expect(parseTag('v0.1.7-staging6')).toEqual({ version: { major: 0, minor: 1, patch: 7 }, staging: 6 });
		expect(parseTag('v0.1.7')).toEqual({ version: { major: 0, minor: 1, patch: 7 }, staging: null });
		expect(parseTag('v0.1.7-staging')).toEqual({ version: { major: 0, minor: 1, patch: 7 }, staging: 0 });
	});

	it('ignores non-semver refs', () => {
		expect(parseTag('nightly')).toBeNull();
		expect(parseTag('v1.0')).toBeNull();
	});

	it('next staging tag', () => {
		expect(tagFor('staging', parseVersion('0.1.10')!, tags)).toEqual({ tag: 'v0.1.10-staging2', available: true });
	});

	it('first staging tag', () => {
		expect(tagFor('staging', parseVersion('0.2.0')!, tags).tag).toBe('v0.2.0-staging1');
	});

	it('bare staging tag counts as zero', () => {
		expect(tagFor('staging', parseVersion('0.3.0')!, ['v0.3.0-staging']).tag).toBe('v0.3.0-staging1');
	});

	it('staging unavailable once released', () => {
		expect(tagFor('staging', parseVersion('0.1.9')!, tags)).toEqual({ tag: 'v0.1.9-staging2', available: false });
	});

	it('released version unavailable', () => {
		expect(tagFor('release', parseVersion('0.1.9')!, tags)).toEqual({ tag: 'v0.1.9', available: false });
	});

	it('unreleased version available', () => {
		expect(tagFor('release', parseVersion('0.1.10')!, tags)).toEqual({ tag: 'v0.1.10', available: true });
	});

	it('staging suggestions start after highest known version', () => {
		expect(branchSuggestions('staging', tags, branches)).toEqual(['0.1.11', '0.2.0', '1.0.0']);
	});

	it('release suggestions are staged versions without a release branch', () => {
		expect(branchSuggestions('release', tags, branches)).toEqual(['0.1.10']);
	});

	it('previous tag stays in its environment', () => {
		expect(previousTag('v0.1.10-staging2', tags)).toBe('v0.1.10-staging1');
		expect(previousTag('v0.1.10', tags)).toBe('v0.1.9');
		expect(previousTag('v0.1.7-staging6', ['v0.1.7-staging6'])).toBeNull();
	});

	it('branch names', () => {
		expect(parseBranch('staging/0.2.0')).toEqual({ kind: 'staging', version: { major: 0, minor: 2, patch: 0 } });
		expect(parseBranch('release/0.2.0')?.kind).toBe('release');
		expect(parseBranch('staging/v0.2.0')).toBeNull();
		expect(parseBranch('main')).toBeNull();
		expect(branchName('release', parseVersion('0.2.0')!)).toBe('release/0.2.0');
	});
});
