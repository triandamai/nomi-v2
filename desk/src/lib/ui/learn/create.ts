import { goto } from '$app/navigation';
import { learnHref, type LearnPage } from '$lib/domain/learn';
import { FieldErrors, api, toast } from '$lib/ui/client.svelte';

export async function createLearnPage(parentId: number | null) {
	try {
		const page = await api<LearnPage>('POST', '/api/learn', { parentId });
		await goto(learnHref(page));
	} catch (error) {
		if (error instanceof FieldErrors) toast(Object.values(error.errors)[0]);
	}
}
