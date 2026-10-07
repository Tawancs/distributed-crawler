use std::collections::HashMap;
use redis::{aio::MultiplexedConnection, RedisResult};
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
            .key(keys::status_key(job_id))
            .arg(url)
            .arg(job_id)
            .arg(payload)
            .invoke_async(&mut self.conn).await?;

        Ok((result.0 == 1, result.1))
    }

    pub async fn update_job_status_after_pop(&mut self, job_id: &str) -> RedisResult<()> {
        let status_key = keys::status_key(job_id);
        
        let mut pipe = redis::pipe();
        pipe.atomic()
            .hincr(&status_key, "inflight", 1)
            .hincr(&status_key, "frontier_count", -1);
            
        let _: () = pipe.query_async(&mut self.conn).await?;
        
        Ok(())
    }

    pub async fn update_status_after_crawled(&mut self, job_id: &str) -> RedisResult<()> {
        let status_key = keys::status_key(job_id);
        
        let mut pipe = redis::pipe();
        pipe.atomic()
            .hincr(&status_key, "inflight", -1)
            .hincr(&status_key, "crawled_count", 1);
            
        let _: () = pipe.query_async(&mut self.conn).await?;
        
        Ok(())
    }

    pub async fn enqueue_link(&mut self, job_id: &str, url: &str, payload_json: &str) -> RedisResult<bool> {
        let visited_key = keys::visited_key(job_id);
        let status_key = keys::status_key(job_id);
        
        let result: i8 = scripts::ENQUEUE_LINK
            .key(&visited_key)
            .key(keys::SHARED_FRONTIER)
            .key(&status_key)
            .arg(url)
            .arg(payload_json)
            .invoke_async(&mut self.conn).await?;
            
        Ok(result == 1)
    }

    pub async fn update_web_stats(&mut self, job_id: &str, word_count: u64, extension: String) -> RedisResult<()> {
        let stats_key = keys::stats_key(job_id);
        let ext_key = keys::ext_counts_key(job_id);

        let mut pipe = redis::pipe();
        let _: () = pipe.atomic()
                        .cmd("HINCRBY").arg(&stats_key).arg("num_files").arg(1)
                        .cmd("HINCRBY").arg(&stats_key).arg("total_word_count").arg(word_count)
                        .cmd("HINCRBY").arg(&ext_key).arg(extension).arg(1)
                        .query_async(&mut self.conn).await?;

        Ok(())
    }

    pub async fn get_job_status(&mut self, job_id: &str) -> RedisResult<(usize, usize, usize)> {
        let status_key = keys::status_key(job_id);
        let stats_key = keys::stats_key(job_id);
        
        let (status_hash, _): (HashMap<String, i64>, HashMap<String, i64>) = redis::pipe()
            .cmd("HGETALL").arg(&status_key)
            .cmd("HGETALL").arg(&stats_key)
            .query_async(&mut self.conn).await?;
            
        let frontier = status_hash.get("frontier_count").copied().unwrap_or(0).max(0) as usize;
        let inflight = status_hash.get("inflight").copied().unwrap_or(0).max(0) as usize;
        let crawled = status_hash.get("crawled_count").copied().unwrap_or(0).max(0) as usize;
        
        Ok((crawled, frontier, inflight))
    }

    pub async fn get_job_stats(&mut self, job_id: &str) -> RedisResult<(usize, usize, HashMap<String, usize>, u64)> {
        let stats_key = keys::stats_key(job_id);
        let ext_key = keys::ext_counts_key(job_id);
        
        let (stats_hash, ext_hash): (HashMap<String, usize>, HashMap<String, usize>) = redis::pipe()
            .cmd("HGETALL").arg(&stats_key)
            .cmd("HGETALL").arg(&ext_key)
            .query_async(&mut self.conn).await?;
            
        let num_files = stats_hash.get("num_files").copied().unwrap_or(0);
        let total_word_count = stats_hash.get("total_word_count").copied().unwrap_or(0) as u64;
        let num_exts = ext_hash.len();
        
        Ok((num_files, num_exts, ext_hash, total_word_count))
    }

}

