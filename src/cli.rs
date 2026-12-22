use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "curex",
    version,
    about = "Delta sync with verified, atomic writes"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Mark a directory as a cureX destination
    Init {
        dest: PathBuf,
        /// Chunk size in KiB
        #[arg(long, default_value_t = 1024, value_parser = clap::value_parser!(u32).range(4..=65536))]
        chunk_kib: u32,
    },
    /// Copy new and changed data from SRC to DEST
    Sync {
        src: PathBuf,
        dest: PathBuf,
        /// Report what would happen without writing anything
        #[arg(long)]
        dry_run: bool,
        /// Machine-readable output
        #[arg(long)]
        json: bool,
        /// Remove files that cureX copied earlier and that are gone from SRC
        #[arg(long)]
        delete: bool,
        /// Skip OS-accelerated copy and use the buffered path
        #[arg(long)]
        no_accel: bool,
    },
    /// Compare every source file with the destination, chunk by chunk
    Verify {
        src: PathBuf,
        dest: PathBuf,
        #[arg(long)]
        json: bool,
    },
}
