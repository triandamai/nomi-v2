import type { Person } from '$server/accounts';

declare global {
	namespace App {
		interface Locals {
			person: Person | null;
		}
	}
}

export {};
