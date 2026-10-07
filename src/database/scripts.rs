use std::sync::LazyLock;
use redis::Script;

pub static SUBMIT_JOB: LazyLock<Script> = LazyLock::new(|| {
    Script::new(r#"
        local url = ARGV[1]
        local job_id = ARGV[2]
        local payload = ARGV[3]

        local frontier_key = KEYS[1]
        local submitted_key = KEYS[2]
        local visited_key = KEYS[3]
        local status_key = KEYS[4]

        local is_new = redis.call("HSETNX", submitted_key, url, job_id)
        if is_new == 1 then
            redis.call("SADD", visited_key, url)
            redis.call("RPUSH", frontier_key, payload)
            redis.call("HINCRBY", status_key, "frontier_count", 1)
            return {1, job_id}
        else
            local existing_job_id = redis.call("HGET", submitted_key, url)
            return {0, existing_job_id}
        end
    "#)
});

pub static ENQUEUE_LINK: LazyLock<Script> = LazyLock::new(|| {
    Script::new(r#"
        local visited_key = KEYS[1]
        local frontier_key = KEYS[2]
        local status_key = KEYS[3]
        
        local url = ARGV[1]
        local payload = ARGV[2]

        local is_new = redis.call("SADD", visited_key, url)
        
        if is_new == 1 then
            redis.call("RPUSH", frontier_key, payload)
            redis.call("HINCRBY", status_key, "frontier_count", 1)
            return 1
        else
            return 0
        end
    "#)
});