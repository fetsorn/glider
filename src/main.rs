mod config;
mod registry;
mod database;
mod parsers;
mod commands;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "glider", about = "Memory layer for AI CLI tools")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scan sources, update registry, and list all conversations
    Discover {
        /// Output JSON array of all registry entries (non-interactive mode)
        #[arg(long)]
        list: bool,
        /// Re-scan all sources and update name, message_count, date_range for existing entries
        #[arg(long)]
        refresh: bool,
    },
    /// Index included conversations into the search database
    Index,
    /// Search the conversation database
    Search {
        /// Search query
        query: String,
        /// Maximum number of results (default: 20)
        #[arg(long, default_value = "20")]
        limit: usize,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Discover { list, refresh } => {
            commands::discover::run(list, refresh);
        }
        Commands::Index => {
            commands::index::run();
        }
        Commands::Search { query, limit } => {
            commands::search::run(&query, limit);
        }
    }
}
