mod config;
mod database;

use database::redis::RedisClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {    
    let redis_client = RedisClient::new(&config::form_redis_url())?;
    let mut _conn = redis_client.get_connection().await?;
    println!("Successfully connected to Redis!");
    
    Ok(())
}
