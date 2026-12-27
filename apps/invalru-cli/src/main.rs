use clap::{Parser, Subcommand};

use invalru_core::{NAME, VERSION};

#[derive(Debug, Parser)]
#[command(
    name = "invalru",
    version,
    about = "Source Code Security Analysis Engine"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Display project information
    Info,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Info => {
            println!("{NAME} {VERSION}");
            println!("Security Analysis Engine");
        }
    }
}
