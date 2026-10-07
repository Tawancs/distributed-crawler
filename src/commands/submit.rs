use crate::database::redis::get_store_connection;
use crate::model::TaskPayload;
use nanoid::nanoid;

fn print_submitted_urls(job_id: String, url: String) {
    println!("job {}  {}", job_id, url);
}

pub async fn submit_url(redis_addr: &str, urls: Vec<String>) {
    let mut store = get_store_connection(redis_addr).await;

    for url in urls {
        // Check if URL already exists
        if let Ok(Some(existing_job_id)) = store.get_job_id(&url).await {
            print_submitted_urls(existing_job_id, url);
            continue;
        }

        let job_id = nanoid!(4);
        
        let payload = TaskPayload {
            job_id: job_id.clone(),
            url: url.clone(),
            base_path: url.clone(),
        };
        
        let payload_json = serde_json::to_string(&payload).unwrap();
        
        // Atomic submit to prevent race conditions
        match store.submit_task(&url, &job_id, &payload_json).await {
            Ok((_, final_job_id)) => {
                print_submitted_urls(final_job_id, url);
            }
            Err(e) => {
                eprintln!("Failed to submit URL {}: {:?}", url, e);
            }
        }
    }
}
