use std::collections::HashMap;
use std::future::Future;
use std::sync::{LazyLock, Mutex};

use serde_json::Value;

pub(crate) type Way = fn(&mut Value);

static UNDERSTOOD: LazyLock<Mutex<HashMap<String, usize>>> = LazyLock::new(Default::default);

pub(crate) fn as_it_is(_body: &mut Value) {}

/// What came back from asking one way.
pub(crate) trait Answer {
    fn status(&self) -> reqwest::StatusCode;
}

impl Answer for reqwest::Response {
    fn status(&self) -> reqwest::StatusCode {
        self.status()
    }
}

pub(crate) async fn first_understood<Got, Sent>(service: &str, ways: &[Way], body: Value, send: impl Fn(Value) -> Sent) -> Result<Got, reqwest::Error>
where
    Got: Answer,
    Sent: Future<Output = Result<Got, reqwest::Error>>,
{
    let known = understood().get(service).copied().unwrap_or(0).min(ways.len() - 1);
    let mut at = known;
    loop {
        let mut asked = body.clone();
        ways[at](&mut asked);
        let response = send(asked).await?;
        if not_understood(response.status()) && at + 1 < ways.len() {
            at += 1;
            continue;
        }
        if response.status().is_success() && at != known {
            understood().insert(service.to_string(), at);
        }
        return Ok(response);
    }
}

fn not_understood(status: reqwest::StatusCode) -> bool {
    matches!(status.as_u16(), 400 | 422)
}

fn understood() -> std::sync::MutexGuard<'static, HashMap<String, usize>> {
    UNDERSTOOD.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}
