import { describe, expect, it } from 'vitest';
import { m } from '$lib/paraglide/messages';
import { modelSwitchProblem } from './modelSwitch';

const failed = (status: number, message = '') => ({ ok: false as const, status, message, signedOut: status === 401, offline: false });

describe('modelSwitchProblem', () => {
	it('says the plan leaves the model out', () => {
		expect(modelSwitchProblem(failed(402, 'model_not_in_plan'))).toBe(m.model_failed_plan());
	});

	it('says the model is gone when it was turned off or removed', () => {
		expect(modelSwitchProblem(failed(404, 'not_found'))).toBe(m.model_failed_gone());
	});

	it('says the device is offline when the call never left it', () => {
		expect(modelSwitchProblem({ ok: false, status: 0, message: '', signedOut: false, offline: true })).toBe(m.model_failed_offline());
	});

	it('asks to sign in again when the session ran out', () => {
		expect(modelSwitchProblem(failed(401))).toBe(m.model_failed_signed_out());
	});

	it('never shows a status or a code for anything else', () => {
		const detail = modelSwitchProblem(failed(500, 'server_error'));
		expect(detail).toBe(m.model_failed_later());
		expect(detail).not.toMatch(/500|server_error/);
	});
});
