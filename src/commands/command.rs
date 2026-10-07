use crate::cli::{Cli, Commands};
use crate::commands::{node, submit};

pub async fn execute_command(args: Cli) {
    let redis_addr = &args.redis_addr;
    match args.command {
        Commands::Node => { node::start_node(redis_addr).await; }
        Commands::Submit { urls } => { submit::submit_url(redis_addr, urls).await; }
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


