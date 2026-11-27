#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "sigmaos-proton", about = "SigmaOS Proton manager")]
struct Cli {
    #[command(subcommand)]
    cmd: Commands,
}
#[derive(Subcommand)]
enum Commands {
    ListVersions,
    ListGames,
}
fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::ListVersions => println!("No Proton versions configured."),
        Commands::ListGames => println!("No games registered."),
    }
}
