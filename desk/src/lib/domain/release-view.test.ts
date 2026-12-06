import { describe, expect, it } from 'vitest';
import { buildTypeLabel, categoryLabel, emptyCopy, environmentOf, formatBytes, nativeTagPreview, nativeVersionsUrl, noNativeVersionsCopy, pipelineTitle, waitingCopy } from './release-view';

describe('categoryLabel', () => {
	it('names native releases', () => expect(categoryLabel('native')).toBe('Native app'));
	it('names platform releases', () => expect(categoryLabel('platform')).toBe('Platform'));
});

describe('buildTypeLabel', () => {
	it('names release builds', () => expect(buildTypeLabel('release')).toBe('Release'));
	it('names debug builds', () => expect(buildTypeLabel('debug')).toBe('Debug'));
});

describe('emptyCopy', () => {
	it('native', () => expect(emptyCopy('native')).toBe('No native releases yet.'));
	it('platform', () => expect(emptyCopy('platform')).toBe('Nothing released from desk yet.'));
});

describe('waitingCopy', () => {
	it('native looks for the Native Release run', () =>
		expect(waitingCopy({ category: 'native', environment: 'staging', tag: 'native-v1.0.1-staging1' })).toBe('Looking for the Native Release run for native-v1.0.1-staging1…'));
	it('platform staging keeps its wording', () => expect(waitingCopy({ category: 'platform', environment: 'staging', tag: 'v1.4.0-staging2' })).toBe('Looking for the Staging run for v1.4.0-staging2…'));
	it('platform production keeps its wording', () => expect(waitingCopy({ category: 'platform', environment: 'production', tag: 'v1.4.0' })).toBe('Looking for the Release run for v1.4.0…'));
});

describe('pipelineTitle', () => {
	it('native', () => expect(pipelineTitle({ category: 'native', environment: 'production' })).toBe('Native Release pipeline'));
	it('platform', () => expect(pipelineTitle({ category: 'platform', environment: 'staging' })).toBe('Staging pipeline'));
});

describe('environmentOf', () => {
	it('staging branches deploy staging', () => expect(environmentOf('staging')).toBe('staging'));
	it('release branches deploy production', () => expect(environmentOf('release')).toBe('production'));
});

describe('nativeVersionsUrl', () => it('asks for the environment', () => expect(nativeVersionsUrl('staging')).toBe('/api/releases/native-versions?environment=staging')));

describe('nativeTagPreview', () => {
	it('starts staging at 1', () => expect(nativeTagPreview('staging', '1.0.1', ['native-v1.0.0'])).toBe('native-v1.0.1-staging1'));
	it('continues the staging count', () => expect(nativeTagPreview('staging', '1.0.1', ['native-v1.0.1-staging1'])).toBe('native-v1.0.1-staging2'));
	it('appends -debug for debug staging builds', () => expect(nativeTagPreview('staging', '1.0.1', ['native-v1.0.1-staging1'], 'debug')).toBe('native-v1.0.1-staging2-debug'));
	it('production has no suffix', () => expect(nativeTagPreview('production', '1.0.1', [])).toBe('native-v1.0.1'));
	it('production debug appends -debug', () => expect(nativeTagPreview('production', '1.0.1', [], 'debug')).toBe('native-v1.0.1-debug'));
	it('is empty for a bad version', () => expect(nativeTagPreview('staging', '1.0', [])).toBeNull());
});

describe('formatBytes', () => {
	it('bytes', () => expect(formatBytes(512)).toBe('512 B'));
	it('kilobytes', () => expect(formatBytes(2048)).toBe('2 KB'));
	it('megabytes with a decimal', () => expect(formatBytes(15_728_640 / 4)).toBe('3.8 MB'));
	it('large megabytes round', () => expect(formatBytes(48_234_496)).toBe('46 MB'));
	it('never negative', () => expect(formatBytes(-5)).toBe('0 B'));
});

describe('noNativeVersionsCopy', () => {
	it('explains an empty production list', () => expect(noNativeVersionsCopy('production', [])).toBe('No native version is on staging yet. Release one to staging first.'));
	it('stays quiet when production has versions', () => expect(noNativeVersionsCopy('production', ['1.0.1'])).toBeNull());
	it('stays quiet on staging', () => expect(noNativeVersionsCopy('staging', [])).toBeNull());
});
