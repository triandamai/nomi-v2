import { m } from '$lib/paraglide/messages';
import type { Alert, AlertKind, FieldProblem, GoogleError } from './problems';

// The sign-in screens' problems in the person's language: what happened, and what to do next.

const FIELDS: Record<FieldProblem, () => string> = {
	email_required: m.err_email_required,
	email_invalid: m.err_email_invalid,
	email_disposable: m.err_email_disposable,
	password_required: m.err_password_required,
	password_short: m.err_password_short,
	password_mismatch: m.err_password_mismatch,
	wrong_credentials: m.signin_wrong,
	name_required: m.firstrun_name_required,
};

export function sayField(problem: FieldProblem | undefined): string | undefined {
	return problem && FIELDS[problem]();
}

const ALERTS: Record<AlertKind, () => string> = {
	too_many_codes: m.signin_too_many_codes,
	rate_limited: m.auth_rate_limited,
	email_failed: m.signin_email_failed,
	code_email_failed: m.signin_code_email_failed,
	sign_in_failed: m.signin_failed,
	registration_disabled: m.auth_registration_disabled,
	login_disabled: m.auth_login_disabled,
	auth_restricted: m.auth_access_restricted,
	forgot_failed: m.forgot_failed,
	reset_failed: m.reset_failed,
	firstrun_failed: m.firstrun_failed,
	unreachable: m.auth_unreachable,
};

export function sayAlert(alert: Alert): string {
	return ALERTS[alert.kind]();
}

const GOOGLE: Record<GoogleError, () => string> = {
	cancelled: m.google_err_cancelled,
	unavailable: m.google_err_unavailable,
	conflict: m.google_err_conflict,
	expired: m.google_err_expired,
	unverified: m.google_err_unverified,
	invite: m.google_err_invite,
	registration_disabled: m.auth_registration_disabled,
	login_disabled: m.auth_login_disabled,
	auth_restricted: m.auth_access_restricted,
	failed: m.google_err_failed,
};

export function sayGoogle(error: GoogleError): string {
	return GOOGLE[error]();
}
