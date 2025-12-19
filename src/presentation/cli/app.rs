use std::process::ExitCode;

use clap::Parser;

use crate::application::watch::AppError;
use crate::presentation::cli::{command::Command, stk_cli::Cli};

pub fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), AppError> {
    let cli = Cli::parse();

    match cli.command {
        Command::Watch { target, output } => {
            crate::presentation::cli::watch_command::run(target, output)
        }
    }
}
