use redis::{Client, aio::MultiplexedConnection};
use crate::database::store::RedisStore;
use crate::database::listener::RedisListener;

async fn open_connection(redis_addr: &str) -> MultiplexedConnection {
    let client = Client::open(redis_addr).expect("Invalid Redis URL");
    client.get_multiplexed_async_connection().await.expect("Failed connection")
}

pub async fn get_listener_connection(redis_addr: &str) -> RedisListener {
    let client = open_connection(redis_addr).await;
    RedisListener::new(client)
}

pub async fn get_store_connection(redis_addr: &str) -> RedisStore {
    let client = open_connection(redis_addr).await;
    RedisStore::new(client)
}

