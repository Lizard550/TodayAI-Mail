mod accounts;
mod backup;
mod cli;
mod config;
mod gmail;
mod net;
mod server;
mod support;
mod today;
mod web;

use clap::Parser;

use crate::cli::{Cli, Commands};

#[tokio::main]
async fn main() {
    let parsed = Cli::parse();
    // The banner clears the screen, so it belongs to the long running
    // panel only. Terminal commands keep clean, scriptable output.
    if matches!(parsed.command, Commands::Run) {
        support::banner::print_banner();
    }
    if let Err(err) = cli::execute(parsed.command).await {
        support::log::lr(&format!(
            "The command failed because {}",
            support::log::clean_text(&err.to_string(), "of an unknown error")
        ));
        std::process::exit(1);
    }
}
