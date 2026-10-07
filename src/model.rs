use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskPayload {
    pub job_id: String,
    pub url: String,
    pub base_path: String,
}