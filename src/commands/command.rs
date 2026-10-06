use crate::cli::{Cli, Commands};
use crate::commands::node;

pub async fn execute_command(args: Cli) {
    match args.command {
        Commands::Node { redis_addr } => { node::start_node(&redis_addr).await; }
        Commands::Submit { urls } => {
            println!("Submitting URLs: {:?}", urls);
            // Will implement submit later
        }
        Commands::Status { job, follow } => {
            println!("Checking status for job: {} (follow: {})", job, follow);
            // Will implement status later
        }
        Commands::Stats { job } => {
            println!("Checking stats for job: {}", job);
            // Will implement stats later
        }
    }
}


