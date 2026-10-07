use crate::database::redis::open_connection;

pub async fn run_stats(redis_addr: &str, job_id: &str) {
    let mut store = open_connection(redis_addr).await;
    
    match store.get_job_stats(job_id).await {
        Ok((num_files, num_exts, ext_hash, total_word_count)) => {
            println!("$ crawl stats {}", job_id);
            println!("files: {}   extensions: {}   words: {}", num_files, num_exts, total_word_count);
            
            let mut ext_str = String::new();
            for (ext, count) in &ext_hash {
                ext_str.push_str(&format!("{} {}   ", ext, count));
            }
            
            if !ext_str.is_empty() {
                println!("  {}", ext_str.trim_end());
            }
        }
        Err(e) => {
            eprintln!("Failed to fetch stats: {}", e);
        }
    }
}

