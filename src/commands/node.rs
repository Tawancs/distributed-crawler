use std::sync::Arc;
use tokio::sync::Semaphore;
use reqwest::Client as HttpClient;
use crate::database::listener::RedisListener;
use crate::database::redis::open_connection;
use crate::crawler::crawler::execute_crawl;

pub async fn start_node(redis_addr: &str) {
    println!("Connecting to Redis at {}", redis_addr);
    let mut listener = RedisListener::new(redis_addr);
    let store = open_connection(redis_addr).await;

    let semaphore = Arc::new(Semaphore::new(10));
    let http_client = HttpClient::new();

    println!("Crawl node started, waiting for tasks in the shared queue...");
    loop {
        let permit = semaphore.clone().acquire_owned().await.unwrap();

        // wait logic
        let payload = match listener.pop_frontier().await {
            Some(p) => p,
            None => {
                drop(permit);
                continue;
            }
        };

        let mut store_conn = store.clone();
        if let Err(e) = store_conn.update_job_status_after_pop(&payload.job_id).await {
            eprintln!("Failed to update job status for job {}: {}", payload.job_id, e);
        }
        let task_store = store.clone();
        let task_http = http_client.clone();

        // Keep spawning in the loop
        tokio::spawn(async move {
            let _permit = permit; // Permit automatically dropped when task finishes
            let job_id = payload.job_id.clone();
            let mut store_for_cleanup = task_store.clone();
            execute_crawl(payload, task_store, task_http).await;
            
            if let Err(e) = store_for_cleanup.update_status_after_crawled(&job_id).await {
                eprintln!("Failed to update status for job {}: {}", job_id, e);
            }
        });
    }
}
