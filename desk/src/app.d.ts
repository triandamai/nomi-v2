import type { User } from '$lib/domain/types';

declare global {
	namespace App {
		interface Locals {
			user: User | null;
			agentTokenId?: number | null;
			agentTokenName?: string;
		}
		interface Error {
			message: string;
		}
		interface Platform {
			env?: {
				HYPERDRIVE?: { connectionString: string };
				DATABASE_URL?: string;
				[key: string]: unknown;
			};
			context?: {
				waitUntil(promise: Promise<unknown>): void;
			};
		}
	}
}

export {};
