const RAW_ERROR_PATTERNS = [
	/\b[45]\d{2}\s*·\s*[a-z0-9_.-]+/i,
	/\b(400|401|403|404|409|410|422|429|500|502|503|504)\b/,
	/\b(ERR_[A-Z0-9_]+|ECONNREFUSED|ETIMEDOUT|ENOTFOUND|ECONNRESET|too_many_codes)\b/,
	/SQLSTATE\s*\[?[0-9A-Z]{5}\]?/i,
	/\b(PG::\w+|pq:|ERROR:\s*\d{5}|LINE\s+\d+:)/i,
	/panicked at|stack backtrace:|^\s*at\s+\S+:\d+:\d+/im,
	/^\s*exit(\s+status)?\s+\d+\s*$/i,
];

export function sanitizeUiError(raw: string | null | undefined, fallback: string): string {
	const cleaned = raw?.trim();
	if (!cleaned) return fallback;
	for (const pattern of RAW_ERROR_PATTERNS) {
		if (pattern.test(cleaned)) return fallback;
	}
	return cleaned;
}

export function formatBytes(bytes: number): string {
	if (bytes < 1024 * 1024) return `${Math.max(1, Math.round(bytes / 1024))} KB`;
	return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}
