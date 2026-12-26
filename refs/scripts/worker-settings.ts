type WorkerConfig = { vars: Record<string, unknown>; hyperdrive: { binding: string }[] };

const MAY_BE_PUBLIC = ['S3_ENDPOINT', 'S3_BUCKET'];
const ONLY_SECRET = ['S3_ACCESS_KEY_ID', 'S3_SECRET_ACCESS_KEY', 'REFS_PORTAL_KEY'];

export function missingSettings({ vars, hyperdrive }: WorkerConfig, secrets: string[]): string[] {
	const isSecret = (name: string) => secrets.includes(name);
	const hasHyperdrive = hyperdrive.some(({ binding }) => binding === 'HYPERDRIVE');
	return [
		...MAY_BE_PUBLIC.filter((name) => !vars[name] && !isSecret(name)),
		...[...ONLY_SECRET, ...(hasHyperdrive ? [] : ['DATABASE_URL'])].filter((name) => !isSecret(name)),
	];
}
