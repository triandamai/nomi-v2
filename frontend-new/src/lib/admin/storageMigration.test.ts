import { describe, expect, it } from 'vitest';
import {
	defaultEndpointInput,
	filterScannedUsers,
	formatBytes,
	humanizeMigrationProblem,
	summarizeSelection,
	validateEndpointInput,
	type ScanReport,
	type UserScanSummary,
} from './storageMigration';

const sampleCategories = {
	project_file: 1,
	project_publish: 1,
	project_version: 0,
	project_artifact: 0,
	project_seo: 0,
	attachment: 2,
	avatar: 1,
	voice: 0,
	design_image: 0,
	design_export: 0,
	agent_plan: 0,
	data_export: 0,
};

function makeUser(overrides: Partial<UserScanSummary> = {}): UserScanSummary {
	return {
		user_id: '11111111-1111-1111-1111-111111111111',
		email: 'sari@kopi.id',
		display_name: 'Sari',
		files: 5,
		bytes: 1024 * 500,
		already_in_destination: 1,
		to_copy: 4,
		avatar_url_needs_update: false,
		categories: { ...sampleCategories },
		sample_keys: ['avatars/1111/a.png'],
		...overrides,
	};
}

describe('formatBytes', () => {
	it('formats byte counts cleanly across scales', () => {
		expect(formatBytes(0)).toBe('0 B');
		expect(formatBytes(512)).toBe('512 B');
		expect(formatBytes(1536)).toBe('1.5 KB');
		expect(formatBytes(2.5 * 1024 * 1024)).toBe('2.5 MB');
		expect(formatBytes(3 * 1024 * 1024 * 1024)).toBe('3.00 GB');
	});
});

describe('validateEndpointInput', () => {
	it('checks current S3 configuration when use_current is selected', () => {
		expect(validateEndpointInput({ ...defaultEndpointInput(true) }, false)).toEqual({
			use_current: 'current_not_configured',
		});
		expect(validateEndpointInput({ ...defaultEndpointInput(true) }, true)).toEqual({});
	});

	it('requires bucket, access key ID, and secret access key for custom credentials', () => {
		const empty = defaultEndpointInput(false);
		expect(validateEndpointInput(empty, true)).toEqual({
			bucket: 'required',
			access_key_id: 'required',
			secret_access_key: 'required',
		});

		expect(
			validateEndpointInput(
				{
					use_current: false,
					bucket: 'old-bucket',
					region: 'us-east-1',
					access_key_id: 'AKIA123',
					secret_access_key: 'secret',
					endpoint_url: '',
					public_url_base: '',
				},
				true,
			),
		).toEqual({});
	});
});

describe('filterScannedUsers', () => {
	const users = [
		makeUser({
			user_id: '11111111-1111-1111-1111-111111111111',
			email: 'sari@kopi.id',
			display_name: 'Sari Dewi',
		}),
		makeUser({
			user_id: '22222222-2222-2222-2222-222222222222',
			email: 'budi@warung.id',
			display_name: null,
		}),
	];

	it('matches email, display name, or user id case-insensitively', () => {
		expect(filterScannedUsers(users, '')).toHaveLength(2);
		expect(filterScannedUsers(users, 'DEWI').map((u) => u.user_id)).toEqual([users[0].user_id]);
		expect(filterScannedUsers(users, 'WARUNG').map((u) => u.user_id)).toEqual([users[1].user_id]);
		expect(filterScannedUsers(users, '22222222').map((u) => u.user_id)).toEqual([users[1].user_id]);
	});
});

describe('summarizeSelection', () => {
	const scan: ScanReport = {
		source_bucket: 'old-nomi',
		destination_bucket: 'new-nomi',
		source_truncated: false,
		destination_truncated: false,
		total_source_objects: 12,
		total_source_bytes: 1_000_000,
		matched_user_count: 2,
		matched_files: 8,
		matched_bytes: 800_000,
		already_in_destination_files: 2,
		to_copy_files: 6,
		to_copy_bytes: 600_000,
		public_assets: {
			files: 3,
			bytes: 150_000,
			included: true,
			already_in_destination: 1,
		},
		system_souls: { files: 1, bytes: 50_000 },
		unmatched: {
			files: 0,
			bytes: 0,
			by_reason: { unknown_user: 0, unknown_project: 0, unknown_session: 0, unrecognized_prefix: 0 },
			samples: [],
		},
		users: [
			makeUser({ user_id: 'u1', files: 5, bytes: 500_000, already_in_destination: 1, to_copy: 4 }),
			makeUser({ user_id: 'u2', files: 3, bytes: 300_000, already_in_destination: 1, to_copy: 2 }),
		],
	};

	it('sums selected user files and adds public assets when included', () => {
		expect(summarizeSelection(scan, new Set(['u1']), false)).toEqual({
			selectedUsers: 1,
			files: 5,
			bytes: 500_000,
			alreadyInDestination: 1,
			toCopy: 4,
		});

		expect(summarizeSelection(scan, new Set(['u1', 'u2']), true)).toEqual({
			selectedUsers: 2,
			files: 11,
			bytes: 950_000,
			alreadyInDestination: 3,
			toCopy: 8,
		});
	});
});

describe('humanizeMigrationProblem', () => {
	it('returns plain human copy without exposing raw HTTP codes or ERR tokens', () => {
		const msg = humanizeMigrationProblem({ status: 422, message: '422 · same_bucket: Source and destination must be different buckets.' });
		expect(msg).not.toMatch(/\b[45]\d{2}\b/);
		expect(msg).toContain('Source and destination must be different buckets.');

		const unreachable = humanizeMigrationProblem({ status: 503, message: '' });
		expect(unreachable).not.toMatch(/\b503\b/);
		expect(unreachable.length).toBeGreaterThan(10);

		const conflict = humanizeMigrationProblem({ status: 409, message: '' });
		expect(conflict).not.toMatch(/\b409\b/);

		const timeoutCode = humanizeMigrationProblem({ status: 502, message: 'upstream_timeout' });
		expect(timeoutCode).not.toContain('upstream_timeout');
		expect(timeoutCode).not.toMatch(/\b502\b/);
		expect(timeoutCode.length).toBeGreaterThan(10);

		const rateLimited = humanizeMigrationProblem({ status: 429, message: '429 · too_many_codes' });
		expect(rateLimited).not.toContain('too_many_codes');
		expect(rateLimited).not.toMatch(/\b429\b/);
	});
});
