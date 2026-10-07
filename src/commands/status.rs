use crate::database::redis::open_connection;
use std::time::Duration;
use tokio::time::sleep;

pub async fn run_status(redis_addr: &str, job_id: &str, follow: bool) {
    let mut store = open_connection(redis_addr).await;
    
    loop {
        match store.get_job_status(job_id).await {
            Ok((crawled_count, frontier_count, in_flight_count)) => {
                let is_done = frontier_count == 0 && in_flight_count == 0 && crawled_count > 0;
                
                // Clear screen if following (basic ANSI clear)
                if follow {
                    print!("\x1B[2J\x1B[1;1H");
                }
                
                println!("--- Job {} Status ---", job_id);
                println!("Pages Crawled: {}", crawled_count);
                println!("Pages in Frontier: {}", frontier_count);
                println!("Pages in Flight: {}", in_flight_count);
                println!("Status: {}", if is_done { "DONE" } else { "RUNNING" });
                
                if !follow || is_done {
                    break;
                }
                
                sleep(Duration::from_secs(2)).await;
            }
            Err(e) => {
                eprintln!("Failed to fetch status: {}", e);
                break;
            }
        }
    }
}
