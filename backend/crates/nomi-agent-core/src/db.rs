use sqlx::pool::PoolConnection;
use sqlx::{PgPool, Postgres};
use uuid::Uuid;

pub struct Db {
    pool: PgPool,
    held: Option<PoolConnection<Postgres>>,
    turn_job_id: Option<Uuid>,
}

impl Db {
    pub fn new(pool: &PgPool) -> Self {
        Self { pool: pool.clone(), held: None, turn_job_id: None }
    }

    pub fn for_turn(pool: &PgPool, turn_job_id: Uuid) -> Self {
        Self { turn_job_id: Some(turn_job_id), ..Self::new(pool) }
    }

    pub fn turn_job_id(&self) -> Option<Uuid> {
        self.turn_job_id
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
