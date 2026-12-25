import { describe, expect, it } from 'vitest';
import {
	appPreviousTagPreview,
	appTagPreview,
	buildTypeLabel,
	categoryLabel,
	deskPreviousTagPreview,
	deskTagPreview,
	emptyCopy,
	environmentOf,
	followUpLabel,
	formatBytes,
	hasStagingSite,
	nativeTagPreview,
	nativeVersionsUrl,
	needsFollowUpSelection,
	noNativeVersionsCopy,
	pipelineTitle,
	platformPreviousTagPreview,
	platformTagPreview,
	waitingCopy,
} from './release-view';

describe('categoryLabel', () => {
	it('names native releases', () => expect(categoryLabel('native')).toBe('Native app'));
	it('names desk releases', () => expect(categoryLabel('desk')).toBe('Desk'));
	it('names refs and gallery releases', () => {
		expect(categoryLabel('refs')).toBe('Refs');
		expect(categoryLabel('gallery')).toBe('Gallery');
	});
	it('names platform releases', () => expect(categoryLabel('platform')).toBe('Nomi'));
});

describe('followUpLabel', () => {
	it('names patch and hotfix releases', () => {
		expect(followUpLabel('patch')).toBe('Patch');
		expect(followUpLabel('hotfix')).toBe('Hotfix');
	});
});

describe('buildTypeLabel', () => {
	it('names release builds', () => expect(buildTypeLabel('release')).toBe('Release'));
	it('names debug builds', () => expect(buildTypeLabel('debug')).toBe('Debug'));
});

describe('emptyCopy', () => {
	it('native', () => expect(emptyCopy('native')).toBe('No native releases yet.'));
	it('desk', () => expect(emptyCopy('desk')).toBe('No desk releases yet.'));
	it('refs and gallery', () => {
		expect(emptyCopy('refs')).toBe('No refs releases yet.');
		expect(emptyCopy('gallery')).toBe('No gallery releases yet.');
	});
	it('platform', () => expect(emptyCopy('platform')).toBe('No Nomi releases yet.'));
});

describe('waitingCopy', () => {
	it('native looks for the Native Release run', () =>
		expect(waitingCopy({ category: 'native', environment: 'staging', tag: 'native-v1.0.1-staging1' })).toBe('Looking for the Native Release run for native-v1.0.1-staging1…'));
	it('desk looks for the Desk Release run', () =>
		expect(waitingCopy({ category: 'desk', environment: 'production', tag: 'desk-v0.1.37' })).toBe('Looking for the Desk Release run for desk-v0.1.37…'));
	it('platform staging keeps its wording', () => expect(waitingCopy({ category: 'platform', environment: 'staging', tag: 'v1.4.0-staging2' })).toBe('Looking for the Staging run for v1.4.0-staging2…'));
	it('platform production keeps its wording', () => expect(waitingCopy({ category: 'platform', environment: 'production', tag: 'v1.4.0' })).toBe('Looking for the Release run for v1.4.0…'));
});

describe('pipelineTitle', () => {
	it('native', () => expect(pipelineTitle({ category: 'native', environment: 'production' })).toBe('Native Release pipeline'));
	it('desk', () => expect(pipelineTitle({ category: 'desk', environment: 'staging' })).toBe('Desk Release pipeline'));
	it('refs and gallery', () => {
		expect(pipelineTitle({ category: 'refs', environment: 'production' })).toBe('Refs Release pipeline');
		expect(pipelineTitle({ category: 'gallery', environment: 'staging' })).toBe('Gallery Release pipeline');
	});
	it('platform', () => expect(pipelineTitle({ category: 'platform', environment: 'staging' })).toBe('Staging pipeline'));
});

describe('environmentOf', () => {
	it('staging branches deploy staging', () => expect(environmentOf('staging')).toBe('staging'));
	it('release branches deploy production', () => expect(environmentOf('release')).toBe('production'));
});

describe('nativeVersionsUrl', () => it('asks for the environment', () => expect(nativeVersionsUrl('staging')).toBe('/api/releases/native-versions?environment=staging')));

describe('needsFollowUpSelection', () => {
	it('asks only for release branches that already have a production release', () => {
		expect(needsFollowUpSelection('platform', 'release', '0.1.37', ['v0.1.37'])).toBe(true);
		expect(needsFollowUpSelection('platform', 'release', '0.1.37', ['v0.1.37-staging1'])).toBe(false);
		expect(needsFollowUpSelection('platform', 'staging', '0.1.37', ['v0.1.37'])).toBe(false);
		expect(needsFollowUpSelection('desk', 'release', '0.1.37', ['desk-v0.1.37'])).toBe(true);
		expect(needsFollowUpSelection('desk', 'release', '0.1.37', ['v0.1.37'])).toBe(false);
		expect(needsFollowUpSelection('native', 'release', '1.0.0', ['native-v1.0.0'])).toBe(false);
	});
});

describe('platformTagPreview', () => {
	it('previews initial and follow-up production tags', () => {
		expect(platformTagPreview('release', '0.1.37', ['v0.1.37-staging1'])).toBe('v0.1.37');
		expect(platformTagPreview('release', '0.1.37', ['v0.1.37'], 'patch')).toBe('v0.1.37.patch1');
		expect(platformTagPreview('release', '0.1.37', ['v0.1.37'], 'hotfix')).toBe('v0.1.37.hotfix1');
		expect(platformPreviousTagPreview('release', '0.1.37', ['v0.1.36', 'v0.1.37'], 'hotfix')).toBe('v0.1.37');
		expect(platformPreviousTagPreview('release', '0.1.37', ['v0.1.37', 'v0.1.37.hotfix1'], 'hotfix')).toBe('v0.1.37.hotfix1');
	});
});

describe('deskTagPreview', () => {
	it('starts staging at 1', () => expect(deskTagPreview('staging', '0.1.37', ['desk-v0.1.36'])).toBe('desk-v0.1.37-staging1'));
	it('continues the staging count', () => expect(deskTagPreview('staging', '0.1.37', ['desk-v0.1.37-staging1'])).toBe('desk-v0.1.37-staging2'));
	it('first production release has no patch suffix', () => expect(deskTagPreview('release', '0.1.37', ['desk-v0.1.37-staging1'])).toBe('desk-v0.1.37'));
	it('adds .patch1 after a production release', () => expect(deskTagPreview('release', '0.1.37', ['desk-v0.1.37'])).toBe('desk-v0.1.37.patch1'));
	it('increments .patch2 after .patch1', () => expect(deskTagPreview('release', '0.1.37', ['desk-v0.1.37', 'desk-v0.1.37.patch1'])).toBe('desk-v0.1.37.patch2'));
	it('supports hotfix follow-up releases', () => expect(deskTagPreview('release', '0.1.37', ['desk-v0.1.37'], 'hotfix')).toBe('desk-v0.1.37.hotfix1'));
	it('is empty for a bad version', () => expect(deskTagPreview('staging', '1.0', [])).toBeNull());
});

describe('deskPreviousTagPreview', () => {
	it('links patch and hotfix releases back to previous production desk release', () => {
		expect(deskPreviousTagPreview('release', '0.1.37', ['desk-v0.1.36', 'desk-v0.1.37'])).toBe('desk-v0.1.37');
		expect(deskPreviousTagPreview('release', '0.1.37', ['desk-v0.1.36', 'desk-v0.1.37', 'desk-v0.1.37.patch1'])).toBe('desk-v0.1.37.patch1');
		expect(deskPreviousTagPreview('release', '0.1.37', ['desk-v0.1.36', 'desk-v0.1.37'], 'hotfix')).toBe('desk-v0.1.37');
		expect(deskPreviousTagPreview('staging', '0.1.37', ['desk-v0.1.36', 'desk-v0.1.37-staging1'])).toBe('desk-v0.1.37-staging1');
	});
});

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

describe('hasStagingSite', () => {
	it('is true for every app but refs', () => {
		for (const category of ['platform', 'desk', 'native', 'gallery'] as const) expect(hasStagingSite(category)).toBe(true);
		expect(hasStagingSite('refs')).toBe(false);
	});
});

describe('refs and gallery tag previews', () => {
	it('counts each app on its own', () => {
		const tags = ['v0.1.46', 'desk-v0.1.46', 'gallery-v0.1.46-staging1', 'refs-v0.1.45'];
		expect(appTagPreview('refs', 'release', '0.1.46', tags)).toBe('refs-v0.1.46');
		expect(appPreviousTagPreview('refs', 'release', '0.1.46', tags)).toBe('refs-v0.1.45');
		expect(appTagPreview('gallery', 'staging', '0.1.46', tags)).toBe('gallery-v0.1.46-staging2');
		expect(appPreviousTagPreview('gallery', 'staging', '0.1.46', tags)).toBe('gallery-v0.1.46-staging1');
		expect(appTagPreview('gallery', 'release', '0.1.46', tags)).toBe('gallery-v0.1.46');
	});
	it('asks for patch or hotfix once the app itself is in production', () => {
		expect(needsFollowUpSelection('refs', 'release', '0.1.46', ['refs-v0.1.46'])).toBe(true);
		expect(needsFollowUpSelection('refs', 'release', '0.1.46', ['v0.1.46', 'gallery-v0.1.46'])).toBe(false);
		expect(needsFollowUpSelection('gallery', 'release', '0.1.46', ['gallery-v0.1.46'])).toBe(true);
		expect(appTagPreview('refs', 'release', '0.1.46', ['refs-v0.1.46'], 'hotfix')).toBe('refs-v0.1.46.hotfix1');
	});
});
