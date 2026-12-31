//! sniff: find your local Git repositories and jump into one.

mod cli;
mod config;
mod editor;
mod folders;
mod history;
mod repository;
mod scanner;
mod shell;
mod tui;

use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    match cli::Cli::parse().run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("sniff: {error:#}");
            ExitCode::FAILURE
        }
    }
}
