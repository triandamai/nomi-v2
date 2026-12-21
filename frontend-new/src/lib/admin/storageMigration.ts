export type S3EndpointInput = {
	use_current: boolean;
	bucket: string;
	region: string;
	access_key_id: string;
	secret_access_key: string;
	endpoint_url: string;
	public_url_base: string;
};

export type CurrentS3Summary = {
	configured: boolean;
	bucket: string | null;
	region: string | null;
	endpoint_url: string | null;
	public_url_base: string | null;
};

export type CategoryCounts = {
	project_file: number;
	project_publish: number;
	project_version: number;
	project_artifact: number;
	project_seo: number;
	attachment: number;
	avatar: number;
	voice: number;
	design_image: number;
	design_export: number;
	agent_plan: number;
	data_export: number;
};

export type UserScanSummary = {
	user_id: string;
	email: string;
	display_name: string | null;
	files: number;
	bytes: number;
	already_in_destination: number;
	to_copy: number;
	avatar_url_needs_update: boolean;
	categories: CategoryCounts;
	sample_keys: string[];
};

export type UnmatchedReasons = {
	unknown_user: number;
	unknown_project: number;
	unknown_session: number;
	unrecognized_prefix: number;
};

export type UnmatchedSample = {
	key: string;
	size_bytes: number;
	reason: keyof UnmatchedReasons;
};

export type ScanReport = {
	source_bucket: string;
	destination_bucket: string;
	source_truncated: boolean;
	destination_truncated: boolean;
	total_source_objects: number;
	total_source_bytes: number;
	matched_user_count: number;
	matched_files: number;
	matched_bytes: number;
	already_in_destination_files: number;
	to_copy_files: number;
	to_copy_bytes: number;
	public_assets: {
		files: number;
		bytes: number;
		included: boolean;
		already_in_destination: number;
	};
	system_souls: {
		files: number;
		bytes: number;
	};
	unmatched: {
		files: number;
		bytes: number;
		by_reason: UnmatchedReasons;
		samples: UnmatchedSample[];
	};
	users: UserScanSummary[];
};

export type MigrationPhase = 'scanning' | 'running' | 'completed' | 'cancelled' | 'failed';

export type UserMigrationResult = {
	user_id: string;
	email: string;
	display_name: string | null;
	total_files: number;
	copied_files: number;
	skipped_files: number;
	deleted_source_files: number;
	failed_files: number;
	copied_bytes: number;
	avatar_urls_updated: number;
	categories: CategoryCounts;
};

export type MigrationErrorItem = {
	key: string;
	user_id: string | null;
	step: string;
	message: string;
};

export type MigrationJobView = {
	id: string;
	phase: MigrationPhase;
	started_at: string;
	finished_at: string | null;
	source_label: string;
	destination_label: string;
	include_public_assets: boolean;
	delete_from_source: boolean;
	skip_existing: boolean;
	total_files: number;
	total_bytes: number;
	processed_files: number;
	processed_bytes: number;
	copied_files: number;
	skipped_files: number;
	deleted_source_files: number;
	failed_files: number;
	avatar_urls_updated: number;
	public_assets_copied: number;
	public_assets_skipped: number;
	public_assets_failed: number;
	current_key: string | null;
	fatal_error: string | null;
	users: UserMigrationResult[];
	errors: MigrationErrorItem[];
};

export type MigrationStatusResponse = {
	can_manage: boolean;
	current_s3: CurrentS3Summary;
	job: MigrationJobView | null;
};

export type EndpointTestResponse = {
	success: boolean;
	bucket: string | null;
	message: string;
};

export type EndpointFieldError = 'current_not_configured' | 'required';

export type EndpointValidationErrors = {
	use_current?: EndpointFieldError;
	bucket?: EndpointFieldError;
	access_key_id?: EndpointFieldError;
	secret_access_key?: EndpointFieldError;
};

export type SelectionSummary = {
	selectedUsers: number;
	files: number;
	bytes: number;
	alreadyInDestination: number;
	toCopy: number;
};

export function defaultEndpointInput(useCurrent: boolean): S3EndpointInput {
	return {
		use_current: useCurrent,
		bucket: '',
		region: 'us-east-1',
		access_key_id: '',
		secret_access_key: '',
		endpoint_url: '',
		public_url_base: '',
	};
}

export function formatBytes(bytes: number): string {
	if (!Number.isFinite(bytes) || bytes <= 0) return '0 B';
	if (bytes < 1024) return `${Math.round(bytes)} B`;
	if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
	if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
	return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
}

export function validateEndpointInput(
	endpoint: S3EndpointInput,
	currentConfigured: boolean,
): EndpointValidationErrors {
	if (endpoint.use_current) {
		return currentConfigured ? {} : { use_current: 'current_not_configured' };
	}
	const errors: EndpointValidationErrors = {};
	if (!endpoint.bucket.trim()) errors.bucket = 'required';
	if (!endpoint.access_key_id.trim()) errors.access_key_id = 'required';
	if (!endpoint.secret_access_key.trim()) errors.secret_access_key = 'required';
	return errors;
}

export function filterScannedUsers(users: UserScanSummary[], query: string): UserScanSummary[] {
	const needle = query.trim().toLowerCase();
	if (!needle) return users;
	return users.filter((u) => {
		const email = u.email.toLowerCase();
		const display = (u.display_name ?? '').toLowerCase();
		const id = u.user_id.toLowerCase();
		return email.includes(needle) || display.includes(needle) || id.includes(needle);
	});
}

export function summarizeSelection(
	scan: ScanReport,
	selectedIds: Set<string>,
	includePublicAssets: boolean,
): SelectionSummary {
	let selectedUsers = 0;
	let files = 0;
	let bytes = 0;
	let alreadyInDestination = 0;
	let toCopy = 0;

	for (const user of scan.users) {
		if (!selectedIds.has(user.user_id)) continue;
		selectedUsers += 1;
		files += user.files;
		bytes += user.bytes;
		alreadyInDestination += user.already_in_destination;
		toCopy += user.to_copy;
	}

	if (includePublicAssets && scan.public_assets.files > 0) {
		files += scan.public_assets.files;
		bytes += scan.public_assets.bytes;
		alreadyInDestination += scan.public_assets.already_in_destination;
		toCopy += Math.max(0, scan.public_assets.files - scan.public_assets.already_in_destination);
	}

	return {
		selectedUsers,
		files,
		bytes,
		alreadyInDestination,
		toCopy,
	};
}

export function humanizeMigrationProblem(problem: { status?: number; message?: string | null }): string {
	const raw = (problem.message ?? '').trim();
	let cleaned = raw
		.replace(/^\s*[45]\d{2}\s*(?:[·:\-]\s*)?(?:[a-z0-9_]+\s*(?:[·:\-]\s*)?)?/i, '')
		.replace(/\bERR_[A-Z0-9_]+\b/g, '')
		.replace(/\b[45]\d{2}\b/g, '')
		.trim();

	if (/^[a-z][a-z0-9]*(?:_[a-z0-9]+)+$/i.test(cleaned) || /^[A-Z0-9_]{2,}$/.test(cleaned)) {
		cleaned = '';
	}

	if (cleaned) return cleaned;

	if (problem.status === 409) {
		return 'A storage migration is already running. Wait for it to finish or cancel it first.';
	}
	if (problem.status === 403) {
		return 'You do not have permission to run storage migrations.';
	}
	if (problem.status === 404) {
		return 'No active storage migration job was found.';
	}
	if (problem.status === 429) {
		return 'Too many storage requests at once. Wait a moment and try again.';
	}
	if (problem.status === 502 || problem.status === 503 || problem.status === 504) {
		return 'Could not reach the storage server right now. Check your connection and try again.';
	}
	return 'Could not complete the storage request. Check your credentials and try again.';
}
