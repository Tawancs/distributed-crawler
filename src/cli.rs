use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "crawl")]
#[command(about = "Distributed web crawler CLI")]
pub(crate) struct Cli {
    #[arg(short, long, global = true, env = "REDIS_URL", default_value = "redis://127.0.0.1/")]
    pub redis_addr: String,
    #[command(subcommand)]
    pub(crate) command: Commands,
}

#[derive(Subcommand)]
pub(crate) enum Commands {
    Node,
    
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


