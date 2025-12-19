use clap::Parser;

use crate::presentation::cli::command::Command;

#[derive(Debug, Parser)]
#[command(
    name = "stk",
    about = "Shunkan Taihi Kun (instant backup CLI)",
    version
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}
