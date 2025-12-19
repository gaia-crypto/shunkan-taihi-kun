use std::path::PathBuf;

use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum Command {
    Watch {
        target: PathBuf,

        #[arg(short = 'o', long = "output")]
        output: Option<PathBuf>,
    },
}
