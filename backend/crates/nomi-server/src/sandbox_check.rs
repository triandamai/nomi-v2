//! Admin → Configuration → Sandbox → Test: makes one real sandbox the way a project's is made, uses
//! it, and deletes it again whatever happened, so an admin sees the step that fails.

use std::collections::BTreeMap;
use std::time::Duration;

use nomi_sandbox::fly_sprites::sprite_name_from_key;
use nomi_sandbox::{CreateSpec, ExecOutput, NetworkPolicy, SandboxError, SandboxId, SandboxProvider, SandboxState, Ttl};
use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::configuration::{SandboxBackend, SandboxConfig};
use crate::sandbox_devserver::DEV_PORT;
use crate::sandbox_manager::{create_provider_sandbox, network_policy_for_backend};

/// Marks a sandbox made only to test the settings.
pub const TEST_LABEL: &str = "nomi-sandbox-test";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    Create,
    Start,
    Command,
    Packages,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    NotSetUp,
    Refused,
    Billing,
    NoRoom,
    RateLimited,
    Unreachable,
    TooSlow,
    CommandFailed,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub step: Step,
    pub reason: Reason,
    /// What the provider or the command said, without status numbers or error codes.
    pub said: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Outcome {
    pub failure: Option<Failure>,
    /// A test sandbox that could not be deleted.
    pub left_behind: Option<SandboxId>,
    /// One to delete again later, because it could not be deleted or may still be appearing.
    pub delete_later: Option<SandboxId>,
}

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub work: Duration,
    pub cleanup: Duration,
    pub poll: Duration,
}

/// Together under the 100 seconds a proxy waits for an answer.
const LIMITS: Limits = Limits { work: Duration::from_secs(65), cleanup: Duration::from_secs(20), poll: Duration::from_secs(1) };
/// How soon the provider stops a test sandbox by itself, should Nomi stop before deleting it.
const TEST_TTL: Ttl = Ttl::Seconds(600);
/// How long to wait before deleting one again that may still have been appearing.
const DELETE_LATER_SECS: f64 = 120.0;
const COMMAND_TIMEOUT: Duration = Duration::from_secs(15);
const PACKAGES_TIMEOUT: Duration = Duration::from_secs(30);
const READY: &str = "nomi-ready";
const PACKAGES_COMMAND: &str = "npm view is-number version --fetch-retries=0 --fetch-timeout=20000";
const SAID_CHARS: usize = 300;
/// How long the small app server gets to answer.
const SERVER_TIMEOUT: Duration = Duration::from_secs(20);

/// Test the provider in `cfg`. A sandbox that could not be deleted goes to the deletion outbox,
/// which the worker keeps trying.
pub async fn run(pool: &PgPool, provider: &dyn SandboxProvider, cfg: &SandboxConfig) -> Outcome {
    let test = Uuid::new_v4();
    let spec = CreateSpec {
        size: cfg.size,
        ttl: TEST_TTL,
        from_snapshot: None,
        idempotency_key: format!("sandbox-test-{test}"),
        labels: BTreeMap::from([(TEST_LABEL.to_string(), test.to_string())]),
    };
    let policy = match network_policy_for_backend(&cfg.backend, cfg.network_policy.as_ref()) {
        Ok(policy) => policy.cloned(),
        Err(e) => return Outcome { failure: Some(failed(Step::Create, &e)), ..Outcome::default() },
    };
    let expected = matches!(cfg.backend, SandboxBackend::Fly { .. }).then(|| SandboxId(sprite_name_from_key(&spec.idempotency_key)));
    let outcome = check(provider, spec, policy, expected, LIMITS).await;
    if let Some(id) = &outcome.delete_later {
        let queued = sqlx::query(
            "INSERT INTO sandbox_deletions (provider, sandbox_id, retry_at) VALUES ($1, $2, now() + make_interval(secs => $3)) ON CONFLICT (sandbox_id) DO NOTHING",
        )
        .bind(cfg.backend.name())
        .bind(&id.0)
        .bind(DELETE_LATER_SECS)
        .execute(pool)
        .await;
        if let Err(e) = queued {
            tracing::warn!(sandbox_id = %id.0, error = %e, "sandbox test: queueing the test sandbox for deletion failed");
        }
    }
    outcome
}

/// Make a sandbox from `spec`, use it, and delete it. `expected` is the name the provider will give
/// it, when that is known before it answers.
pub async fn check(provider: &dyn SandboxProvider, spec: CreateSpec, policy: Option<NetworkPolicy>, expected: Option<SandboxId>, limits: Limits) -> Outcome {
    let labels = spec.labels.clone();
    let mut step = Step::Create;
    let mut made = None;
    let mut unanswered = false;
    let work = tokio::time::timeout(limits.work, use_one(provider, spec, policy, limits.poll, &mut step, &mut made)).await;
    let failure = match work {
        Ok(Ok(())) => None,
        Ok(Err(failure)) => {
            unanswered = failure.reason == Reason::Unreachable;
            Some(failure)
        }
        Err(_) => {
            unanswered = true;
            Some(Failure { step, reason: Reason::TooSlow, said: None })
        }
    };
    let mut outcome = Outcome { failure, ..Outcome::default() };
    match made {
        Some(id) => {
            if delete(provider, &id, limits).await.is_err() {
                outcome.left_behind = Some(id.clone());
                outcome.delete_later = Some(id);
            }
        }
        None => {
            for id in unconfirmed(provider, &labels, expected, limits).await {
                match delete(provider, &id, limits).await {
                    Ok(()) if unanswered => outcome.delete_later = Some(id),
                    Ok(()) => {}
                    // The key itself is refused, so nothing was made with it.
                    Err(SandboxError::Refused(_)) => tracing::warn!(sandbox_id = %id.0, "sandbox test: looking for a leftover was refused"),
                    // No answer to the create either: it may not exist, so it isn't claimed to.
                    Err(_) if unanswered => outcome.delete_later = Some(id),
                    Err(_) => {
                        outcome.left_behind = Some(id.clone());
                        outcome.delete_later = Some(id);
                    }
                }
            }
        }
    }
    outcome
}

async fn use_one(
    provider: &dyn SandboxProvider,
    spec: CreateSpec,
    policy: Option<NetworkPolicy>,
    poll: Duration,
    step: &mut Step,
    made: &mut Option<SandboxId>,
) -> Result<(), Failure> {
    let id = create_provider_sandbox(provider, spec, policy.as_ref()).await.map_err(|e| failed(Step::Create, &e))?.id;
    *made = Some(id.clone());
    *step = Step::Start;
    loop {
        match provider.get(&id).await.map_err(|e| failed(Step::Start, &e))?.state {
            SandboxState::Running => break,
            SandboxState::Gone | SandboxState::Error => return Err(Failure { step: Step::Start, reason: Reason::Other, said: None }),
            _ => tokio::time::sleep(poll).await,
        }
    }
    *step = Step::Command;
    let out = provider.exec(&id, &format!("echo {READY}"), COMMAND_TIMEOUT).await.map_err(|e| failed(Step::Command, &e))?;
    if out.exit_code != Some(0) || !out.stdout.contains(READY) {
        return Err(command_failed(Step::Command, &out));
    }
    serve(provider, &id, poll).await?;
    *step = Step::Packages;
    let out = provider.exec(&id, PACKAGES_COMMAND, PACKAGES_TIMEOUT).await.map_err(|e| failed(Step::Packages, &e))?;
    if out.exit_code != Some(0) {
        return Err(command_failed(Step::Packages, &out));
    }
    Ok(())
}

/// Start a small app server in the background and give its port an address, as a project's preview does.
async fn serve(provider: &dyn SandboxProvider, id: &SandboxId, poll: Duration) -> Result<(), Failure> {
    let server = format!("exec node -e \"require('http').createServer((_, r) => r.end('{READY}')).listen({DEV_PORT}, '0.0.0.0')\"");
    let handle = provider.exec_detached(id, &server).await.map_err(|e| {
        let mut failure = failed(Step::Command, &e);
        if failure.reason == Reason::Other {
            failure.reason = Reason::CommandFailed;
            failure.said = server_said("The app server didn’t start.", failure.said.as_deref());
        }
        failure
    })?;
    let answers = format!("curl -sf -o /dev/null http://localhost:{DEV_PORT}/");
    let started = tokio::time::Instant::now();
    loop {
        let out = provider.exec(id, &answers, COMMAND_TIMEOUT).await.map_err(|e| failed(Step::Command, &e))?;
        if out.exit_code == Some(0) {
            break;
        }
        let status = provider.process_status(id, &handle, 0, 0).await.map_err(|e| failed(Step::Command, &e))?;
        let why = match status.running {
            false => "The app server stopped.",
            true if started.elapsed() >= SERVER_TIMEOUT => "The app server didn’t answer.",
            true => {
                tokio::time::sleep(poll).await;
                continue;
            }
        };
        let printed = if status.stderr.trim().is_empty() { &status.stdout } else { &status.stderr };
        tracing::warn!(exit_code = ?status.exit_code, why, "sandbox test: the app server failed");
        return Err(Failure { step: Step::Command, reason: Reason::CommandFailed, said: server_said(why, Some(printed)) });
    }
    provider.expose_port(id, DEV_PORT).await.map(|_| ()).map_err(|e| failed(Step::Command, &e))
}

fn server_said(why: &str, detail: Option<&str>) -> Option<String> {
    short(&format!("{why} {}", detail.unwrap_or_default()))
}

async fn unconfirmed(provider: &dyn SandboxProvider, labels: &BTreeMap<String, String>, expected: Option<SandboxId>, limits: Limits) -> Vec<SandboxId> {
    if let Some(id) = expected {
        return vec![id];
    }
    let Ok(Ok(listed)) = tokio::time::timeout(limits.cleanup, provider.list()).await else { return Vec::new() };
    let ours = labels.get(TEST_LABEL);
    listed.into_iter().filter(|sandbox| ours.is_some() && sandbox.labels.get(TEST_LABEL) == ours).map(|sandbox| sandbox.id).collect()
}

async fn delete(provider: &dyn SandboxProvider, id: &SandboxId, limits: Limits) -> Result<(), SandboxError> {
    let tries = async {
        loop {
            match provider.delete(id).await {
                Ok(()) | Err(SandboxError::NotFound) => return Ok(()),
                Err(e) if e.is_retryable() => tokio::time::sleep(limits.poll).await,
                Err(e) => return Err(e),
            }
        }
    };
    tokio::time::timeout(limits.cleanup, tries).await.unwrap_or_else(|_| Err(SandboxError::Unavailable("deleting took too long".to_string())))
}

fn failed(step: Step, error: &SandboxError) -> Failure {
    tracing::warn!(?step, error = %error, "sandbox test: a step failed");
    let (reason, said) = match error {
        SandboxError::BillingRequired => (Reason::Billing, None),
        SandboxError::OutOfCapacity { .. } => (Reason::NoRoom, None),
        SandboxError::RateLimited { .. } => (Reason::RateLimited, None),
        SandboxError::Unavailable(_) => (Reason::Unreachable, None),
        SandboxError::Refused(detail) => (Reason::Refused, plain(detail)),
        SandboxError::Other(detail) => (Reason::Other, plain(detail)),
        SandboxError::NotFound | SandboxError::SnapshotExpired => (Reason::Other, None),
    };
    Failure { step, reason, said }
}

fn command_failed(step: Step, out: &ExecOutput) -> Failure {
    let output = if out.stderr.trim().is_empty() { &out.stdout } else { &out.stderr };
    tracing::warn!(?step, exit_code = ?out.exit_code, "sandbox test: the command failed");
    Failure { step, reason: Reason::CommandFailed, said: short(output) }
}

/// A provider's explanation without the status number and error code in front of it.
fn plain(detail: &str) -> Option<String> {
    let detail = detail.trim();
    let detail = match detail.split_once(' ') {
        Some((status, rest)) if status.len() == 3 && status.bytes().all(|b| b.is_ascii_digit()) => rest.trim(),
        _ => detail,
    };
    let detail = match detail.split_once(": ") {
        Some((code, rest)) if code.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_') => rest,
        _ => detail,
    };
    if let Ok(body) = serde_json::from_str::<serde_json::Value>(detail) {
        if let Some(errors) = body["errors"].as_array() {
            let items: Vec<&str> = errors.iter().filter_map(|e| e.as_str()).collect();
            return short(&items.join("\n"));
        }
        if let Some(errors) = body["errors"].as_object() {
            let items: Vec<String> = errors
                .iter()
                .filter_map(|(field, msgs)| {
                    let list: Vec<&str> = msgs.as_array()?.iter().filter_map(|m| m.as_str()).collect();
                    (!list.is_empty()).then(|| format!("{field}: {}", list.join(", ")))
                })
                .collect();
            return short(&items.join("\n"));
        }
        if let Some(text) = body["message"]
            .as_str()
            .or_else(|| body["detail"].as_str())
            .or_else(|| body["error"]["message"].as_str())
            .or_else(|| body["error"].as_str())
        {
            return short(text);
        }
        return None;
    }
    if detail.starts_with(['<', '{', '[']) {
        return None;
    }
    short(detail)
}

fn short(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.chars().take(SAID_CHARS).collect())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use nomi_sandbox::{ExecOutput, FakeProvider, SandboxError, SandboxState, Size, Ttl};

    use super::*;

    const LIMITS: Limits = Limits { work: Duration::from_millis(300), cleanup: Duration::from_millis(300), poll: Duration::from_millis(5) };

    fn spec() -> CreateSpec {
        CreateSpec {
            size: Size::Small,
            ttl: Ttl::Seconds(600),
            from_snapshot: None,
            idempotency_key: "sandbox-test-1".to_string(),
            labels: BTreeMap::from([(TEST_LABEL.to_string(), "1".to_string())]),
        }
    }

    fn working() -> FakeProvider {
        let fake = FakeProvider::new();
        fake.on_exec("echo", ExecOutput { exit_code: Some(0), stdout: "nomi-ready\n".into(), stderr: String::new() });
        fake
    }

    async fn run(fake: &FakeProvider) -> Outcome {
        check(fake, spec(), None, None, LIMITS).await
    }

    fn made(fake: &FakeProvider) -> bool {
        fake.calls().iter().any(|call| call.starts_with("create "))
    }

    async fn nothing_left(fake: &FakeProvider) -> bool {
        fake.list().await.unwrap().is_empty()
    }

    #[tokio::test]
    async fn a_working_provider_passes_and_keeps_no_sandbox() {
        let fake = working();
        assert_eq!(run(&fake).await, Outcome::default());
        let calls = fake.calls().join("\n");
        assert!(calls.contains("create sandbox-test-1") && calls.contains("exec fake-1 echo") && calls.contains("npm view"), "{calls}");
        assert!(nothing_left(&fake).await);
    }

    #[tokio::test]
    async fn the_allowlist_is_applied_the_way_a_project_gets_it() {
        let fake = working().with_network_policy_support();
        let policy = NetworkPolicy { rules: vec![serde_json::json!({ "domain": "registry.npmjs.org", "port": 443 })] };
        assert_eq!(check(&fake, spec(), Some(policy), None, LIMITS).await, Outcome::default());
        assert!(fake.calls().iter().any(|call| call.contains("network_policy")), "{:?}", fake.calls());
        assert!(nothing_left(&fake).await);
    }

    #[tokio::test]
    async fn a_refused_create_says_why_in_the_providers_words_without_its_codes() {
        let fake = working();
        fake.fail_next(SandboxError::Refused("400 invalid_request: private_access must be one of: admins, org_users".into()));
        let failure = run(&fake).await.failure.unwrap();
        assert_eq!((failure.step, failure.reason), (Step::Create, Reason::Refused));
        assert_eq!(failure.said.as_deref(), Some("private_access must be one of: admins, org_users"));
    }

    #[tokio::test]
    async fn a_full_account_is_told_apart() {
        let fake = working();
        fake.fail_next(SandboxError::BillingRequired);
        assert_eq!(run(&fake).await.failure, Some(Failure { step: Step::Create, reason: Reason::Billing, said: None }));
    }

    #[tokio::test]
    async fn a_sandbox_that_never_starts_is_deleted() {
        let fake = working();
        fake.start_as(SandboxState::Starting);
        let outcome = run(&fake).await;
        assert_eq!(outcome.failure, Some(Failure { step: Step::Start, reason: Reason::TooSlow, said: None }));
        assert!(made(&fake) && nothing_left(&fake).await);
        assert_eq!(outcome.left_behind, None);
    }

    #[tokio::test]
    async fn a_command_with_no_answer_fails_and_is_cleaned_up() {
        let fake = FakeProvider::new();
        let outcome = run(&fake).await;
        assert_eq!(outcome.failure.map(|f| (f.step, f.reason)), Some((Step::Command, Reason::CommandFailed)));
        assert!(made(&fake) && nothing_left(&fake).await);
    }

    #[tokio::test]
    async fn a_blocked_package_registry_is_its_own_step() {
        let fake = working();
        fake.on_exec("npm view", ExecOutput { exit_code: Some(1), stdout: String::new(), stderr: "npm error network request blocked".into() });
        let outcome = run(&fake).await;
        assert_eq!(outcome.failure, Some(Failure { step: Step::Packages, reason: Reason::CommandFailed, said: Some("npm error network request blocked".into()) }));
        assert!(made(&fake) && nothing_left(&fake).await);
    }

    #[tokio::test]
    async fn an_app_server_is_started_and_given_an_address_the_way_a_project_is() {
        let fake = working();
        assert_eq!(run(&fake).await, Outcome::default());
        let calls = fake.calls().join("\n");
        assert!(calls.contains("exec_detached fake-1") && calls.contains("expose_port fake-1 5173"), "{calls}");
    }

    #[tokio::test]
    async fn an_app_server_that_cannot_be_started_fails_the_test() {
        let fake = working();
        fake.fail_calls("exec_detached", Some(SandboxError::Other("no such folder".into())));
        let outcome = run(&fake).await;
        let said = Some("The app server didn’t start. no such folder".into());
        assert_eq!(outcome.failure, Some(Failure { step: Step::Command, reason: Reason::CommandFailed, said }));
        assert!(made(&fake) && nothing_left(&fake).await);
    }

    #[tokio::test]
    async fn an_app_server_that_stops_says_what_it_printed() {
        let fake = working();
        fake.on_exec("curl", ExecOutput { exit_code: Some(7), stdout: String::new(), stderr: String::new() });
        fake.set_process_logs("", "node: not found");
        fake.exit_processes_after(0, 127);
        let outcome = run(&fake).await;
        let said = Some("The app server stopped. node: not found".into());
        assert_eq!(outcome.failure, Some(Failure { step: Step::Command, reason: Reason::CommandFailed, said }));
        assert!(nothing_left(&fake).await);
    }

    #[tokio::test]
    async fn a_refused_address_for_the_app_server_says_why() {
        let fake = working();
        fake.fail_calls("expose_port", Some(SandboxError::Refused("400 invalid private_access type".into())));
        let failure = run(&fake).await.failure.unwrap();
        assert_eq!((failure.step, failure.reason), (Step::Command, Reason::Refused));
        assert_eq!(failure.said.as_deref(), Some("invalid private_access type"));
    }

    #[tokio::test]
    async fn a_sandbox_that_cannot_be_deleted_is_named() {
        let fake = working();
        fake.fail_calls("delete", Some(SandboxError::Unavailable("503 down".into())));
        let outcome = run(&fake).await;
        let left = Some(SandboxId("fake-1".into()));
        assert_eq!((outcome.failure, outcome.left_behind, outcome.delete_later), (None, left.clone(), left));
    }

    #[tokio::test]
    async fn one_made_before_the_create_failed_is_found_and_deleted() {
        let fake = working();
        fake.create(spec()).await.unwrap();
        fake.fail_calls("create", Some(SandboxError::Refused("400 bad rule".into())));
        let outcome = run(&fake).await;
        assert_eq!(outcome.failure.map(|f| f.step), Some(Step::Create));
        assert!(nothing_left(&fake).await);
    }

    #[tokio::test]
    async fn a_create_that_got_no_answer_is_deleted_again_later() {
        let fake = working();
        fake.fail_calls("create", Some(SandboxError::Unavailable("connection reset".into())));
        let name = SandboxId("nomi-sandbox-test-1".into());
        let outcome = check(&fake, spec(), None, Some(name.clone()), LIMITS).await;
        assert_eq!(outcome.failure, Some(Failure { step: Step::Create, reason: Reason::Unreachable, said: None }));
        assert_eq!((outcome.left_behind, outcome.delete_later), (None, Some(name)));
    }

    #[tokio::test]
    async fn a_refused_key_does_not_claim_a_leftover() {
        let fake = working();
        fake.fail_calls("", Some(SandboxError::Refused("401 unauthorized: invalid token".into())));
        let outcome = check(&fake, spec(), None, Some(SandboxId("nomi-sandbox-test-1".into())), LIMITS).await;
        assert_eq!(outcome.failure, Some(Failure { step: Step::Create, reason: Reason::Refused, said: Some("invalid token".into()) }));
        assert_eq!((outcome.left_behind, outcome.delete_later), (None, None));
    }

    #[test]
    fn a_list_of_errors_is_read_and_a_page_is_not_shown() {
        assert_eq!(plain(r#"400 {"errors":["invalid private_access type"]}"#).as_deref(), Some("invalid private_access type"));
        assert_eq!(plain(r#"400 {"error":"invalid private_access"}"#).as_deref(), Some("invalid private_access"));
        assert_eq!(plain(r#"400 {"errors":{"url_settings":["is invalid"]}}"#).as_deref(), Some("url_settings: is invalid"));
        assert_eq!(plain(r#"403 {"detail":"Sprites 2 is not enabled"}"#).as_deref(), Some("Sprites 2 is not enabled"));
        assert_eq!(plain("502 <html><body>Bad gateway</body></html>"), None);
    }
}
