use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
struct Cli {
    /// The command to execute
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Inspect the FIT file
    Inspect {
        /// The path to the FIT file
        path: PathBuf,
    },

    /// Calculate the distance in the FIT file
    Distance {
        /// The path to the FIT file
        path: PathBuf,
    },

    /// Analyze a specific segment in the FIT file
    Segment {
        /// The path to the FIT file
        path: PathBuf,
        /// The path to the segments configuration file
        segments_config_path: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Inspect { path } => fitlab::inspect(path)?,
        Command::Distance { path } => fitlab::distance(path)?,
        Command::Segment {
            path,
            segments_config_path,
        } => {
            fitlab::segment(path, segments_config_path)?;
        }
    }
    Ok(())
}
