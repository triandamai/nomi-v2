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
	}
}

export {};
