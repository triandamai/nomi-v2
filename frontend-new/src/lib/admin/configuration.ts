import { m } from '$lib/paraglide/messages';
import type { ConfigField, ConfigSection, SandboxTestReason, SandboxTestResult, SandboxTestStep } from './api';

const messages = m as unknown as Record<string, (() => string) | undefined>;
const humanize = (name: string) => name.charAt(0).toUpperCase() + name.slice(1).replace(/_/g, ' ');

export const SECTION_NAME = /^[a-z][a-z_]{0,31}$/;

export function sectionSlug(name: string): string {
	return name.replace(/_/g, '-');
}

export function sectionHref(name: string): string {
	return `/admin/configuration/${sectionSlug(name)}`;
}

export function sectionNameFromSlug(slug: string): string | null {
	if (!/^[a-z][a-z_-]{0,31}$/.test(slug)) return null;
	if (slug.endsWith('-') || slug.endsWith('_') || /[_-]{2}/.test(slug)) return null;
	const normalized = slug.replace(/-/g, '_');
	return SECTION_NAME.test(normalized) ? normalized : null;
}

export const CONFIG_GROUP_KEYS = ['core', 'auth', 'runtime', 'features', 'payments', 'other'] as const;
export type ConfigGroupKey = (typeof CONFIG_GROUP_KEYS)[number];

export const CONFIG_GROUP_SECTIONS: Record<Exclude<ConfigGroupKey, 'other'>, readonly string[]> = {
	core: ['attachments', 'storage', 'smtp'],
	auth: ['auth_access', 'google', 'github'],
	runtime: ['domains', 'hosting', 'sumopod', 'build_runner', 'relay', 'sandbox'],
	features: ['agent_loop', 'playground', 'support_feature', 'community', 'open_connector'],
	payments: ['payment', 'xendit', 'doku', 'billing'],
};

export const DEFAULT_AUTH_ALLOWED_DOMAINS = 'nomi.build';

function normalizeAllowedDomainList(raw: string | null | undefined): string[] {
	const seen = new Set<string>();
	const domains: string[] = [];
	for (const part of (raw ?? '').split(',')) {
		const cleaned = part.trim().replace(/^@+/, '').replace(/\.+$/, '').toLowerCase();
		if (cleaned && !seen.has(cleaned)) {
			seen.add(cleaned);
			domains.push(cleaned);
		}
	}
	return domains;
}

export function parseAllowedDomains(raw: string | null | undefined): string[] {
	const domains = normalizeAllowedDomainList(raw);
	return domains.length > 0 ? domains : [DEFAULT_AUTH_ALLOWED_DOMAINS];
}

export function formatAllowedDomains(raw: string | null | undefined): string {
	return normalizeAllowedDomainList(raw).join(', ');
}

export function authAccessToggleOn(fields: Map<string, ConfigField>, name: 'disable_registration' | 'disable_login'): boolean {
	return fields.get(name)?.value?.trim().toLowerCase() === 'on';
}

export function groupLabel(key: ConfigGroupKey): string {
	return messages[`admin_config_group_${key}`]?.() ?? humanize(key);
}

export function groupConfigSections<T extends { name: string }>(
	sections: readonly T[],
): { key: ConfigGroupKey; sections: T[] }[] {
	const byName = new Map(sections.map((section) => [section.name, section]));
	const assigned = new Set<string>();
	const groups: { key: ConfigGroupKey; sections: T[] }[] = [];

	for (const key of CONFIG_GROUP_KEYS) {
		if (key === 'other') continue;
		const items: T[] = [];
		for (const name of CONFIG_GROUP_SECTIONS[key]) {
			const section = byName.get(name);
			if (section) {
				items.push(section);
				assigned.add(name);
			}
		}
		if (items.length > 0) groups.push({ key, sections: items });
	}

	const other = sections.filter((section) => !assigned.has(section.name));
	if (other.length > 0) groups.push({ key: 'other', sections: other });
	return groups;
}

export function summarizeSection(section: ConfigSection): { total: number; saved: number; env: number; configured: number } {
	let saved = 0;
	let env = 0;
	for (const field of section.fields) {
		if (field.source === 'saved') saved += 1;
		else if (field.source === 'environment') env += 1;
	}
	return { total: section.fields.length, saved, env, configured: saved + env };
}

export function sectionLabel(section: string): { title: string; description: string | undefined } {
	return { title: messages[`admin_cfg_${section}`]?.() ?? humanize(section), description: messages[`admin_cfg_${section}_desc`]?.() };
}

export const fieldLabel = (section: string, field: string): string => messages[`admin_cfg_${section}_${field}`]?.() ?? humanize(field);

export const TESTABLE = ['storage', 'hosting', 'sandbox', 'xendit', 'doku'];

export const BUILD_RUNNER_KINDS = ['boat', 'nirvana', 'fly', 'shipyard'] as const;
export type BuildRunnerKind = (typeof BUILD_RUNNER_KINDS)[number];

export function isBuildRunnerKind(value: string | null | undefined): value is BuildRunnerKind {
	return value === 'boat' || value === 'nirvana' || value === 'fly' || value === 'shipyard';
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

export const HOSTING_PROVIDERS = ['shipyard', 'cloudflare', 'fly', 'cloud_run'] as const;
export type HostingProvider = (typeof HOSTING_PROVIDERS)[number];

export const HOSTING_PROVIDER_SPECS: Record<HostingProvider, readonly string[]> = {
	shipyard: [],
	cloudflare: [
		'cf_account_id',
		'cf_api_token',
		'cf_dispatch_namespace',
		'cf_kv_namespace_id',
		'cf_zone_id',
		'cf_api_base',
	],
	fly: [
		'fly_api_token',
		'fly_org_slug',
		'fly_region',
		'fly_app_prefix',
		'fly_runtime_image',
		'fly_memory_mb',
		'fly_api_base',
	],
	cloud_run: [
		'gcp_service_account_key',
		'gcp_region',
		'gcp_image_repository',
		'gcp_memory_mb',
		'gcp_max_instances',
		'gcp_runtime_image',
		'gcp_api_base',
		'gcp_max_apps',
		'gcp_publishes_per_day',
	],
};

export function isHostingProvider(value: string | null | undefined): value is HostingProvider {
	return (HOSTING_PROVIDERS as readonly (string | null | undefined)[]).includes(value);
}

export function hostingProviderLabel(provider: HostingProvider): string {
	return messages[`admin_cfg_hosting_provider_${provider}`]?.() ?? humanize(provider);
}

export type PartitionedHostingFields = {
	provider: ConfigField | undefined;
	byProvider: Record<HostingProvider, ConfigField[]>;
	extra: ConfigField[];
};

export function partitionHostingFields(fields: ConfigField[]): PartitionedHostingFields {
	const byName = new Map(fields.map((field) => [field.name, field]));
	const owned = new Set<string>(['provider']);
	const byProvider: Record<HostingProvider, ConfigField[]> = {
		shipyard: [],
		cloudflare: [],
		fly: [],
		cloud_run: [],
	};
	for (const id of HOSTING_PROVIDERS) {
		for (const name of HOSTING_PROVIDER_SPECS[id]) {
			owned.add(name);
			const field = byName.get(name);
			if (field) byProvider[id].push(field);
		}
	}
	const extra = fields.filter((field) => !owned.has(field.name));
	return { provider: byName.get('provider'), byProvider, extra };
}

export const SANDBOX_PROVIDERS = ['boat', 'nirvana', 'fly'] as const;
export type SandboxProvider = (typeof SANDBOX_PROVIDERS)[number];

export type SandboxProviderSpec = {
	id: SandboxProvider;
	enabledField: string;
	credentialField: string;
	fieldNames: readonly string[];
	requiredFields: readonly string[];
};

export const SANDBOX_PROVIDER_SPECS: Record<SandboxProvider, SandboxProviderSpec> = {
	boat: {
		id: 'boat',
		enabledField: 'boat_enabled',
		credentialField: 'api_key',
		fieldNames: ['api_base', 'api_key'],
		requiredFields: ['api_key'],
	},
	nirvana: {
		id: 'nirvana',
		enabledField: 'nirvana_enabled',
		credentialField: 'nirvana_api_key',
		fieldNames: ['nirvana_api_base', 'nirvana_api_key', 'nirvana_vm_id', 'nirvana_image'],
		requiredFields: ['nirvana_api_key', 'nirvana_vm_id'],
	},
	fly: {
		id: 'fly',
		enabledField: 'fly_enabled',
		credentialField: 'fly_api_token',
		fieldNames: ['fly_api_base', 'fly_api_token', 'fly_egress_domains', 'fly_image'],
		requiredFields: ['fly_api_token', 'fly_egress_domains'],
	},
};

export function isSandboxProvider(value: string | null | undefined): value is SandboxProvider {
	return value === 'boat' || value === 'nirvana' || value === 'fly';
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

export function sandboxFieldsMissing(fields: Map<string, ConfigField>, provider: SandboxProvider): string[] {
	return SANDBOX_PROVIDER_SPECS[provider].requiredFields.filter((name) => fields.get(name)?.set === false);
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

export type SandboxTestFeedback = { ok: true; result: SandboxTestResult } | { ok: false; detail?: string } | null;

const SANDBOX_TEST_STEP: Record<SandboxTestStep, (inputs: { provider: string }) => string> = {
	create: m.admin_cfg_sandbox_test_step_create,
	start: m.admin_cfg_sandbox_test_step_start,
	command: m.admin_cfg_sandbox_test_step_command,
	packages: m.admin_cfg_sandbox_test_step_packages,
};

const SANDBOX_TEST_REASON: Record<Exclude<SandboxTestReason, 'not_set_up'>, (inputs: { provider: string }) => string> = {
	refused: m.admin_cfg_sandbox_test_why_refused,
	billing: m.admin_cfg_sandbox_test_why_billing,
	no_room: m.admin_cfg_sandbox_test_why_no_room,
	rate_limited: m.admin_cfg_sandbox_test_why_rate_limited,
	unreachable: m.admin_cfg_sandbox_test_why_unreachable,
	too_slow: m.admin_cfg_sandbox_test_why_too_slow,
	command_failed: m.admin_cfg_sandbox_test_why_command_failed,
	other: m.admin_cfg_sandbox_test_why_other,
};

export function sandboxTestNotice(result: SandboxTestResult): { kind: 'success' | 'warning' | 'error'; text: string; detail?: string } {
	const provider = isSandboxProvider(result.provider) ? sandboxProviderLabel(result.provider) : m.admin_cfg_sandbox();
	const leftBehind = result.left_behind ? m.admin_cfg_sandbox_test_left_behind({ provider, name: result.left_behind }) : null;
	if (result.success) {
		return leftBehind
			? { kind: 'warning', text: m.admin_cfg_sandbox_test_ok_left_behind({ provider }), detail: leftBehind }
			: { kind: 'success', text: m.admin_cfg_sandbox_test_ok({ provider }) };
	}
	if (result.reason === 'not_set_up') {
		return {
			kind: 'error',
			text: m.admin_cfg_sandbox_test_not_set_up({ provider }),
			detail: (result.missing ?? []).map((name) => fieldLabel('sandbox', name)).join('\n') || undefined,
		};
	}
	const step = result.step ? SANDBOX_TEST_STEP[result.step] : undefined;
	const why = result.reason ? SANDBOX_TEST_REASON[result.reason] : undefined;
	const said = result.said ? m.admin_cfg_sandbox_test_said({ said: result.said }) : null;
	return {
		kind: 'error',
		text: step ? step({ provider }) : m.admin_config_test_failed(),
		detail: [why?.({ provider }), said, leftBehind].filter(Boolean).join('\n') || undefined,
	};
}
