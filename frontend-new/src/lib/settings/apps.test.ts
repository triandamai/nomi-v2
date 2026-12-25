import { describe, expect, it } from 'vitest';
import { overwriteGetLocale } from '$lib/paraglide/runtime';
import { appLine } from './apps';

const line = (slug: string, description: string) => appLine({ slug, description });

describe('appLine', () => {
	it('says what a popular app is for in our own words, in the person’s language', () => {
		overwriteGetLocale(() => 'en');
		expect(line('slack', 'Post and schedule messages, manage channels and threads, search messages, and look up users.')).toBe('Messages and channels');
		overwriteGetLocale(() => 'id');
		expect(line('slack', 'Post and schedule messages')).toBe('Pesan dan channel');
		overwriteGetLocale(() => 'en');
	});

	it('keeps a short description and drops the full stop', () => {
		expect(line('datascope', 'List users and look up findings.')).toBe('List users and look up findings');
	});

	it('cuts a long one after a whole part, never mid-sentence', () => {
		expect(line('active-campaign', 'Manage CRM contacts, tags, mailing lists, deals, pipelines, accounts, campaigns, and automations.')).toBe('Manage CRM contacts, tags, mailing lists, deals');
		expect(line('adobe', 'Get the current user and IMS profile, list organizations, and validate or revoke tokens.')).toBe('Get the current user and IMS profile');
	});

	it('cuts at a word when there is no part to stop at', () => {
		expect(line('21risk', 'Connect to the compliance and risk management OData API using authenticated proxy requests.')).toBe('Connect to the compliance and risk management…');
	});

	it('leaves out an empty one', () => {
		expect(line('nothing', '  ')).toBeUndefined();
	});
});
