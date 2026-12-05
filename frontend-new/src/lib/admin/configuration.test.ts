import { describe, expect, it } from 'vitest';
import { fieldLabel, sectionLabel } from './configuration';

describe('configuration labels', () => {
	it('names each section and field in the person’s language', () => {
		expect(sectionLabel('smtp')).toEqual({ title: 'Email', description: 'The server Nomi sends codes, invites and notices through.' });
		expect(fieldLabel('sandbox', 'idle_stop_secs')).toBe('Stop when idle for (seconds)');
	});

	it('names the sandbox provider switch and each provider’s fields', () => {
		expect(fieldLabel('sandbox', 'provider')).toBe('Provider');
		expect(fieldLabel('sandbox', 'api_key')).toBe('boat.dev key');
		expect(fieldLabel('sandbox', 'nirvana_api_key')).toBe('Nirvana key');
		expect(fieldLabel('sandbox', 'nirvana_vm_id')).toBe('Nirvana Sandbox VM id');
	});

	it('shows a section or field the backend adds later by its own name', () => {
		expect(sectionLabel('billing_v2')).toEqual({ title: 'Billing v2', description: undefined });
		expect(fieldLabel('smtp', 'retry_after_secs')).toBe('Retry after secs');
	});
});
