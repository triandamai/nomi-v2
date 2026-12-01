import type { User } from '$lib/domain/types';

declare global {
	namespace App {
		interface Locals {
			user: User | null;
		}
		interface Error {
			message: string;
		}
	}
}

export {};
