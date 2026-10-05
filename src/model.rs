use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct WebStats {
    pub num_files: usize,
    pub num_exts: usize,
    pub ext_counts: HashMap<String, usize>,
    pub total_word_count: u64,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct WebStatus {
    pub crawled_count: usize,
    pub frontier_count: usize,
    pub in_flight_count: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskPayload {
    pub job_id: String,
    pub url: String,
    pub base_path: String,
}