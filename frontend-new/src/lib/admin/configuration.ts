import { m } from '$lib/paraglide/messages';
import type { ConfigField } from './api';

const messages = m as unknown as Record<string, (() => string) | undefined>;
const humanize = (name: string) => name.charAt(0).toUpperCase() + name.slice(1).replace(/_/g, ' ');

export function sectionLabel(section: string): { title: string; description: string | undefined } {
	return { title: messages[`admin_cfg_${section}`]?.() ?? humanize(section), description: messages[`admin_cfg_${section}_desc`]?.() };
}

export const fieldLabel = (section: string, field: string): string => messages[`admin_cfg_${section}_${field}`]?.() ?? humanize(field);

export const TESTABLE = ['storage', 'xendit', 'doku'];

export const SANDBOX_PROVIDERS = ['boat', 'nirvana'] as const;
export type SandboxProvider = (typeof SANDBOX_PROVIDERS)[number];

export type SandboxProviderSpec = {
	id: SandboxProvider;
	enabledField: string;
	credentialField: string;
	fieldNames: readonly string[];
};

export const SANDBOX_PROVIDER_SPECS: Record<SandboxProvider, SandboxProviderSpec> = {
	boat: {
		id: 'boat',
		enabledField: 'boat_enabled',
		credentialField: 'api_key',
		fieldNames: ['api_base', 'api_key'],
	},
	nirvana: {
		id: 'nirvana',
		enabledField: 'nirvana_enabled',
		credentialField: 'nirvana_api_key',
		fieldNames: ['nirvana_api_base', 'nirvana_api_key', 'nirvana_vm_id', 'nirvana_image'],
	},
};

export function isSandboxProvider(value: string | null | undefined): value is SandboxProvider {
	return value === 'boat' || value === 'nirvana';
}

export function sandboxProviderLabel(provider: SandboxProvider): string {
	return messages[`admin_cfg_sandbox_provider_${provider}`]?.() ?? humanize(provider);
}

export function sandboxProviderEnabled(fields: Map<string, ConfigField>, provider: SandboxProvider): boolean {
	const spec = SANDBOX_PROVIDER_SPECS[provider];
	const toggle = fields.get(spec.enabledField);
	if (toggle?.source === 'saved') return toggle.value === 'on';
	return Boolean(fields.get(spec.credentialField)?.set);
}

export type SandboxProviderFields = {
	spec: SandboxProviderSpec;
	enabledField: ConfigField | undefined;
	fields: ConfigField[];
};

export type PartitionedSandboxFields = {
	enabled: ConfigField | undefined;
	provider: ConfigField | undefined;
	providers: SandboxProviderFields[];
	shared: ConfigField[];
};

export function partitionSandboxFields(fields: ConfigField[]): PartitionedSandboxFields {
	const byName = new Map(fields.map((field) => [field.name, field]));
	const owned = new Set<string>(['enabled', 'provider']);
	const providers = SANDBOX_PROVIDERS.map((id) => {
		const spec = SANDBOX_PROVIDER_SPECS[id];
		owned.add(spec.enabledField);
		const providerFields: ConfigField[] = [];
		for (const name of spec.fieldNames) {
			owned.add(name);
			const field = byName.get(name);
			if (field) providerFields.push(field);
		}
		return { spec, enabledField: byName.get(spec.enabledField), fields: providerFields };
	});
	const shared = fields.filter((field) => !owned.has(field.name));
	return { enabled: byName.get('enabled'), provider: byName.get('provider'), providers, shared };
}
