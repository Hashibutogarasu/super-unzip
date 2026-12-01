mod cli;
mod encoding;
mod error;
mod path;
mod rar_extractor;
mod zip_extractor;

use std::fs;
use std::process::ExitCode;

use clap::{CommandFactory, Parser};
use clap_complete::CompleteEnv;

use crate::cli::Cli;
use crate::error::{Error, Result};

fn main() -> ExitCode {
    CompleteEnv::with_factory(Cli::command).complete();

    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    let password = if cli.password {
        Some(rpassword::prompt_password("Password: ").map_err(Error::Password)?)
    } else {
        None
    };

    fs::create_dir_all(&cli.destination).map_err(|e| Error::io(&cli.destination, e))?;

    if cli.rar {
        rar_extractor::extract(&cli.file, &cli.destination, password.as_deref())
    } else {
        zip_extractor::extract(&cli.file, &cli.destination, password.as_deref())
    }
}
