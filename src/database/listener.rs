use redis::{Commands, Client, RedisResult};
use tokio::sync::mpsc;
use crate::model::TaskPayload;
use crate::database::keys;

pub struct RedisListener {
    receiver: mpsc::Receiver<TaskPayload>,
}

impl RedisListener {
    pub fn new(redis_addr: &str) -> Self {
        let (tx, rx) = mpsc::channel(100);
        let client = Client::open(redis_addr).expect("Invalid Redis URL");
        
        // Spawn a completely separate OS thread that is immune to async deadlocks
        std::thread::spawn(move || {
            // Use the standard synchronous connection
            let mut conn = client.get_connection().expect("Failed listener connection");
            
            loop {
                // Pure synchronous BLPOP. Guaranteed to never freeze the app.
                let result: RedisResult<Option<(String, String)>> = 
                    conn.blpop(keys::SHARED_FRONTIER, 0.0);

                match result {
                    Ok(Some((_, json))) => {
                        match serde_json::from_str::<TaskPayload>(&json) {
                            Ok(payload) => {
                                // Send the payload back into the async Tokio world
                                if tx.blocking_send(payload).is_err() {
                                    break; // App is shutting down, kill the thread
                                }
                            }
                            Err(e) => eprintln!("Failed to parse payload: {} -> {}", e, json),
                        }
                    }
                    Ok(None) => continue,
                    Err(e) => {
                        eprintln!("Redis error in pop_frontier: {}", e);
                        std::thread::sleep(std::time::Duration::from_secs(1)); // Backoff to prevent spam
                    }
                }
            }
        });

        Self { receiver: rx }
    }

    pub async fn pop_frontier(&mut self) -> Option<TaskPayload> {
        self.receiver.recv().await
    }
}