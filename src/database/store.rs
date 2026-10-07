use redis::{aio::MultiplexedConnection, RedisResult, Script};
use crate::database::keys::{SHARED_FRONTIER, SHARED_SUBMITTED_URLS};
use crate::database::scripts;
use crate::database::keys;

#[derive(Clone)]
pub struct RedisStore {
    conn: MultiplexedConnection,
}

impl RedisStore {
    pub fn new(conn: MultiplexedConnection) -> Self {
        Self { conn }
    }

    pub async fn get_job_id(&mut self, url: &str) -> RedisResult<Option<String>> {
        redis::cmd("HGET").arg(SHARED_SUBMITTED_URLS).arg(url).query_async(&mut self.conn).await
    }

    pub async fn submit_task(&mut self, url: &str, job_id: &str, payload: &str) -> RedisResult<(bool, String)> {

        let result: (i8, String) = scripts::SUBMIT_JOB
            .key(SHARED_FRONTIER)
            .key(SHARED_SUBMITTED_URLS)
            .key(keys::visited_key(job_id))
            .arg(url)
            .arg(job_id)
            .arg(payload)
            .invoke_async(&mut self.conn).await?;

        Ok((result.0 == 1, result.1))
    }
}

