use std::sync::Arc;
use tokio::sync::Semaphore;
use reqwest::Client as HttpClient;
use crate::database::redis::get_listener_connection;
use crate::database::redis::get_store_connection;

pub async fn start_node(redis_addr: &str) {
    println!("Connecting to Redis at {}", redis_addr);
    let mut listener = get_listener_connection(redis_addr).await;
    let store = get_store_connection(redis_addr).await;

    let semaphore = Arc::new(Semaphore::new(10));
    let http_client = HttpClient::new();

    println!("Crawl node started, waiting for tasks in the shared queue...");
    loop {
        // wait logic
        let payload = match listener.pop_frontier().await {
            Some(p) => p,
            None => continue,
        };

        let permit = semaphore.clone().acquire_owned().await.unwrap();
        let task_store = store.clone();
        let task_http = http_client.clone();

        // Keep spawning in the loop
        tokio::spawn(async move {
            let _permit = permit; // Permit automatically dropped when task finishes
            // TODO: crawl the page
        });
    }
}
