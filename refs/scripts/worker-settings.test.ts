import { unstable_readConfig } from 'wrangler';
import { describe, expect, it } from 'vitest';
import { missingSettings } from './worker-settings.ts';

const EVERY_SECRET = ['DATABASE_URL', 'REFS_PORTAL_KEY', 'S3_ACCESS_KEY_ID', 'S3_SECRET_ACCESS_KEY', 'S3_BUCKET', 'S3_ENDPOINT'];
const without = (...names: string[]) => EVERY_SECRET.filter((name) => !names.includes(name));

describe('the settings a release needs', () => {
	it('misses nothing when every setting is a secret', () => {
		expect(missingSettings({ vars: {}, hyperdrive: [] }, EVERY_SECRET)).toEqual([]);
	});

	it('accepts the bucket and its address from the config file', () => {
		const config = { vars: { S3_BUCKET: 'pictures', S3_ENDPOINT: 'https://pictures.example' }, hyperdrive: [] };
		expect(missingSettings(config, without('S3_BUCKET', 'S3_ENDPOINT'))).toEqual([]);
	});

	it('names every setting that is nowhere, or empty in the config file', () => {
		expect(missingSettings({ vars: { S3_BUCKET: '' }, hyperdrive: [] }, without('S3_BUCKET', 'REFS_PORTAL_KEY'))).toEqual(['S3_BUCKET', 'REFS_PORTAL_KEY']);
	});

	it('never accepts a password or key from the config file', () => {
		const names = ['S3_ACCESS_KEY_ID', 'S3_SECRET_ACCESS_KEY', 'REFS_PORTAL_KEY', 'DATABASE_URL'];
		const config = { vars: Object.fromEntries(names.map((name) => [name, 'in the open'])), hyperdrive: [] };
		expect(missingSettings(config, without(...names))).toEqual(names);
	});

	it('needs no database address when Hyperdrive has it', () => {
		expect(missingSettings({ vars: {}, hyperdrive: [{ binding: 'HYPERDRIVE' }] }, without('DATABASE_URL'))).toEqual([]);
	});

	it('releases to the Worker that serves refs.nomi.build', () => {
		expect(unstable_readConfig({ config: 'wrangler.jsonc' }).name).toBe('nomi-refs-production');
	});
});
