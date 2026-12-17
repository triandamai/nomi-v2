import { m } from '$lib/paraglide/messages';
import type { ConfigField } from './api';

const messages = m as unknown as Record<string, (() => string) | undefined>;
const humanize = (name: string) => name.charAt(0).toUpperCase() + name.slice(1).replace(/_/g, ' ');

export function sectionLabel(section: string): { title: string; description: string | undefined } {
	return { title: messages[`admin_cfg_${section}`]?.() ?? humanize(section), description: messages[`admin_cfg_${section}_desc`]?.() };
}

export const fieldLabel = (section: string, field: string): string => messages[`admin_cfg_${section}_${field}`]?.() ?? humanize(field);

export const TESTABLE = ['storage', 'hosting', 'xendit', 'doku'];

export const BUILD_RUNNER_KINDS = ['boat', 'nirvana', 'shipyard'] as const;
export type BuildRunnerKind = (typeof BUILD_RUNNER_KINDS)[number];

export function isBuildRunnerKind(value: string | null | undefined): value is BuildRunnerKind {
	return value === 'boat' || value === 'nirvana' || value === 'shipyard';
}

export function buildRunnerLabel(kind: BuildRunnerKind): string {
	return messages[`admin_cfg_build_runner_kind_${kind}`]?.() ?? humanize(kind);
}

export function buildRunnerEnabled(fields: Map<string, ConfigField>, kind: BuildRunnerKind): boolean {
	const toggle = fields.get(`${kind}_enabled`);
	if (toggle?.source === 'saved') return toggle.value !== 'off';
	return true;
}

export function computeBuildRunnerOrder(
	primary: BuildRunnerKind,
	enabled: Record<BuildRunnerKind, boolean>,
): BuildRunnerKind[] {
	const ordered: BuildRunnerKind[] = [primary];
	for (const kind of BUILD_RUNNER_KINDS) {
		if (!ordered.includes(kind)) ordered.push(kind);
	}
	return ordered.filter((kind) => enabled[kind]);
}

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
