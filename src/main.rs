mod config;
mod database;
mod commands;
mod cli;
mod model;

use clap::Parser;
use cli::Cli;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {    
    let args = Cli::parse();
    
    commands::execute_command(args).await;
    
    Ok(())
}
