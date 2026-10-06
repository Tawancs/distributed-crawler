use clap::{Parser, Subcommand};
use crate::config;
#[derive(Parser)]
#[command(name = "crawl")]
#[command(about = "Distributed web crawler CLI")]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Commands,
}

#[derive(Subcommand)]
pub(crate) enum Commands {
    Node {
        #[arg(long, default_value_t = config::form_redis_url())]
        redis_addr: String,
    },
    
    Submit {
        #[arg(required = true, num_args = 1..)]
        urls: Vec<String>,
    },
    
    Status {
        job: String,

        #[arg(short, long)]
        follow: bool,
    },
    
    Stats {
        job: String,
    },
}


