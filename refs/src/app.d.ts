import type { Person } from '$server/accounts';

declare global {
	namespace App {
		interface Locals {
			person: Person | null;
		}
		interface Platform {
			env?: { HYPERDRIVE?: { connectionString: string }; DATABASE_URL?: string };
			ctx?: { waitUntil: (work: Promise<unknown>) => void };
		}
	}
}

export {};
