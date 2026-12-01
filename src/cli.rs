use std::path::PathBuf;

use clap::{Parser, ValueHint};

#[derive(Parser)]
#[command(version, about = "Extract zip and rar archives, even when file names use legacy encodings")]
pub struct Cli {
    /// Archive file to extract
    #[arg(value_hint = ValueHint::FilePath)]
    pub file: PathBuf,

    /// Destination directory
    #[arg(value_hint = ValueHint::DirPath)]
    pub destination: PathBuf,

    /// Prompt for the archive password on standard input (input is not echoed)
    #[arg(long)]
    pub password: bool,

    /// Treat the archive as a rar file
    #[arg(long)]
    pub rar: bool,
}
