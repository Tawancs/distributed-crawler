use redis::{aio::MultiplexedConnection, AsyncCommands, RedisResult};
use crate::model::TaskPayload;
use crate::database::keys;

pub struct RedisListener {
    listener_conn: MultiplexedConnection,
}

impl RedisListener {
    pub fn new(listener_conn: MultiplexedConnection) -> Self {
        Self { listener_conn }
    }

    pub async fn pop_frontier(&mut self) -> Option<TaskPayload> {
        let result: RedisResult<Option<(String, String)>> = 
            self.listener_conn.blpop(keys::SHARED_FRONTIER, 5.0).await;

        match result {
            Ok(Some((_, json))) => serde_json::from_str(&json).ok(),
            Ok(None) => None,
            Err(_) => None,
        }
    }
}