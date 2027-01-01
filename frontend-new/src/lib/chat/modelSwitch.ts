import { m } from '$lib/paraglide/messages';
import type { CallResult } from './client';

export function modelSwitchProblem(result: Extract<CallResult<unknown>, { ok: false }>): string {
	if (result.offline) return m.model_failed_offline();
	if (result.signedOut) return m.model_failed_signed_out();
	if (result.status === 402) return m.model_failed_plan();
	if (result.status === 404) return m.model_failed_gone();
	return m.model_failed_later();
}
