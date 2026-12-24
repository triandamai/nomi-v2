use std::time::Duration;

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

const DEFAULT_MAX_CONNECTIONS: u32 = 40;
const WAIT_FOR_A_CONNECTION: Duration = Duration::from_secs(10);

pub async fn connect(url: &str) -> Result<PgPool, sqlx::Error> {
    let size = std::env::var("DATABASE_MAX_CONNECTIONS").ok();
    options(pool_size(size.as_deref())).connect(url).await
}

fn options(max_connections: u32) -> PgPoolOptions {
    PgPoolOptions::new().max_connections(max_connections).acquire_timeout(WAIT_FOR_A_CONNECTION)
}

fn pool_size(setting: Option<&str>) -> u32 {
    setting.and_then(|value| value.trim().parse().ok()).filter(|size| *size > 0).unwrap_or(DEFAULT_MAX_CONNECTIONS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unreadable_size_falls_back_to_forty() {
        assert_eq!(pool_size(Some(" 25 ")), 25);
        for unreadable in [None, Some(""), Some("many"), Some("0"), Some("-3")] {
            assert_eq!(pool_size(unreadable), 40, "{unreadable:?}");
        }
    }

    #[sqlx::test]
    async fn a_full_pool_gives_up_after_the_wait(_: PgPoolOptions, connect: sqlx::postgres::PgConnectOptions) {
        let full = options(1);
        assert_eq!(full.get_acquire_timeout(), Duration::from_secs(10));
        let pool = full.acquire_timeout(Duration::from_millis(200)).connect_with(connect).await.unwrap();
        let _held = pool.acquire().await.unwrap();
        assert!(matches!(pool.acquire().await, Err(sqlx::Error::PoolTimedOut)));
    }
}
