use std::sync::LazyLock;

use tokio::sync::watch;

static REQUESTED: LazyLock<watch::Sender<bool>> = LazyLock::new(|| watch::Sender::new(false));
static WORKING: LazyLock<watch::Sender<usize>> = LazyLock::new(|| watch::Sender::new(0));

pub fn request() {
    REQUESTED.send_replace(true);
}

pub fn requested() -> bool {
    *REQUESTED.borrow()
}

pub async fn when_requested() {
    let _ = REQUESTED.subscribe().wait_for(|requested| *requested).await;
}

pub struct Working(());

pub fn working() -> Working {
    WORKING.send_modify(|jobs| *jobs += 1);
    Working(())
}

impl Drop for Working {
    fn drop(&mut self) {
        WORKING.send_modify(|jobs| *jobs -= 1);
    }
}

pub fn jobs_running() -> usize {
    *WORKING.borrow()
}

pub async fn when_idle() {
    let _ = WORKING.subscribe().wait_for(|jobs| *jobs == 0).await;
}
