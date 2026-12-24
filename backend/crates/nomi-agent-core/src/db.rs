use sqlx::pool::PoolConnection;
use sqlx::{PgPool, Postgres};

pub struct Db {
    pool: PgPool,
    held: Option<PoolConnection<Postgres>>,
}

impl Db {
    pub fn new(pool: &PgPool) -> Self {
        Self { pool: pool.clone(), held: None }
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    pub async fn conn(&mut self) -> Result<&mut PoolConnection<Postgres>, sqlx::Error> {
        let conn = match self.held.take() {
            Some(conn) => conn,
            None => self.pool.acquire().await?,
        };
        Ok(self.held.insert(conn))
    }

    pub fn rest(&mut self) {
        self.held = None;
    }
}
