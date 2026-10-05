use std::env;

fn get_env(key: &str, fallback: &str) -> String {
    env::var(key).unwrap_or_else(|_| fallback.to_string())
}

pub(crate) fn form_redis_url() -> String {
    let redis_host = get_env("REDIS_HOST", "localhost");
    let redis_port = get_env("REDIS_PORT", "6379");
    let redis_password = get_env("REDIS_PASSWORD", "");
    let redis_db = get_env("REDIS_DB", "0");

    if redis_password.is_empty() {
        format!("redis://{}:{}/{}", redis_host, redis_port, redis_db)
    } else {
        format!("redis://:{}@{}:{}/{}", redis_password, redis_host, redis_port, redis_db)
    }
}