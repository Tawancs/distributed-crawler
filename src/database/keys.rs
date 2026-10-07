pub const SHARED_FRONTIER: &str = "shared:frontier";
// url -> job-id
pub const SHARED_SUBMITTED_URLS: &str = "shared:submitted_urls";

pub fn visited_key(job_id: &str) -> String {
    format!("crawler-task::{}::visited", job_id)
}

pub fn stats_key(job_id: &str) -> String {
    format!("crawler-task::{}::stats", job_id)
}

pub fn ext_counts_key(job_id: &str) -> String {
    format!("crawler-task::{}::ext_counts", job_id)
}

pub fn status_key(job_id: &str) -> String {
    format!("crawler-task::{}::status", job_id)
}
