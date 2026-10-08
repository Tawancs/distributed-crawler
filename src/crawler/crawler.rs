use reqwest::{Client, header};
use std::collections::HashSet;
use crate::database::store::RedisStore;
use crate::model::TaskPayload;
use crate::crawler::parser::{calculate_page_stats, extract_valid_links};

pub async fn execute_crawl(payload: TaskPayload, mut store: RedisStore, http_client: Client) {
    match http_client.get(&payload.url).send().await {
        Ok(response) => {
            let content_type = response
                .headers()
                .get(header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_string();

            if let Ok(html) = response.text().await {
                let (words, ext) = calculate_page_stats(&payload.url, &html, &content_type);
                let _ = store.update_web_stats(&payload.job_id, words, ext).await;
                
                let next_urls = extract_valid_links(&html, &payload.url, &payload.base_path);

                // Deduplicate URLs found on this page so we don't spam Redis
                let mut unique_urls = HashSet::new();
                for url in next_urls {
                    unique_urls.insert(url);
                }

                for cleaned_url in unique_urls {
                    let payload_json = serde_json::to_string(&TaskPayload {
                        job_id: payload.job_id.clone(),
                        url: cleaned_url.clone(),
                        base_path: payload.base_path.clone(),
                    }).unwrap();
                        
                    let _ = store.enqueue_link(&payload.job_id, &cleaned_url, &payload_json).await;
                }
            }
        }
        Err(e) => eprintln!("HTTP fetch failed for {}: {}", payload.url, e),
    }
}