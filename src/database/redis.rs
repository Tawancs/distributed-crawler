use redis::{Client};
use crate::database::store::RedisStore;

pub async fn open_connection(redis_addr: &str) -> RedisStore {
    let client = Client::open(redis_addr).expect("Invalid Redis URL");
    let conn = client.get_multiplexed_async_connection().await.expect("Failed connection");
    RedisStore::new(conn)
}


