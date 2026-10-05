use redis::Client;
use crate::database::store::RedisStore;
use crate::database::listener::RedisListener;

pub async fn open_connections(redis_addr: &str) -> (RedisListener, RedisStore) {
    let client = Client::open(redis_addr).expect("Invalid Redis URL");
    
    let listener_conn = client.get_multiplexed_async_connection().await.expect("Failed listener");
    let writer_conn = client.get_multiplexed_async_connection().await.expect("Failed writer");
    
    let listener = RedisListener::new(listener_conn);
    let store = RedisStore::new(writer_conn);
    
    (listener, store)
}
