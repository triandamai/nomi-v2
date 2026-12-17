import { invalidate } from '$app/navigation';
import { navigating } from '$app/state';

export function refreshInBackground(dependency: `${string}:${string}`): Promise<void> {
	return navigating.to ? Promise.resolve() : invalidate(dependency);
}
