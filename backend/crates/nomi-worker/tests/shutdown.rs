use std::future::{pending, ready};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use nomi_agent_core::handover;
use nomi_worker::shutdown::{run_until_asked_to_stop, serve_until_asked_to_stop};

#[tokio::test]
async fn what_ends_by_itself_ends_the_wait_and_a_stop_signal_lets_open_requests_finish() {
    serve_until_asked_to_stop(ready(Ok(()))).await;
    assert_eq!(run_until_asked_to_stop(ready("one loop")).await, Some("one loop"));

    let finished = Arc::new(AtomicBool::new(false));
    let last_request = finished.clone();
    let running = tokio::spawn(serve_until_asked_to_stop(async move {
        handover::when_requested().await;
        tokio::time::sleep(Duration::from_millis(50)).await;
        last_request.store(true, Ordering::SeqCst);
        Ok(())
    }));
    let loops = tokio::spawn(run_until_asked_to_stop(pending::<&str>()));
    tokio::task::yield_now().await;
    assert!(Command::new("kill").args(["-TERM", &std::process::id().to_string()]).status().unwrap().success());

    tokio::time::timeout(Duration::from_secs(10), running).await.expect("the server stops").unwrap();
    let ended = tokio::time::timeout(Duration::from_secs(10), loops).await.expect("the loops stop").unwrap();
    assert_eq!(ended, None);
    assert!(finished.load(Ordering::SeqCst), "the open request finished first");
}
