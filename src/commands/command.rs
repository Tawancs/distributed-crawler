use crate::cli::{Cli, Commands};
use crate::commands::{node, submit, status, stats};

pub async fn execute_command(args: Cli) {
    let redis_addr = &args.redis_addr;
    match args.command {
        Commands::Node => { node::start_node(redis_addr).await; }
        Commands::Submit { urls } => { submit::submit_url(redis_addr, urls).await; }
        Commands::Status { job, follow } => { status::run_status(redis_addr, &job, follow).await; }
        Commands::Stats { job } => { stats::run_stats(redis_addr, &job).await; }
    }
}