use clap::{Parser, Subcommand};

mod detectors;
mod report;

#[derive(Parser)]
#[command(name = "sentinel", about = "Soroban smart contract security analyzer")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scan a Soroban contract for vulnerabilities
    Scan {
        /// Path to the contract source file
        #[arg(short, long)]
        contract: String,

        /// Output format: text or json
        #[arg(short, long, default_value = "text")]
        output: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Scan { contract, output } => {
            println!("Scanning contract: {}", contract);
            let findings = detectors::run_all(&contract);
            report::print(&findings, &output);
        }
    }
}
