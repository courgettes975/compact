use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "rle", version, about = "RLE Archive — CLI (Phase 02 : détection de format)")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Détecte le format d'une archive (lecture seule).
    Detect {
        file: PathBuf,
        /// Sortie JSON.
        #[arg(long)]
        json: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Detect { file, json } => match rle_core::detect(&file) {
            Ok(f) => {
                if json {
                    println!("{}", serde_json::json!({ "file": file, "format": format!("{f:?}") }));
                } else {
                    println!("{f:?}");
                }
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("erreur : {e}");
                ExitCode::from(2)
            }
        },
    }
}
