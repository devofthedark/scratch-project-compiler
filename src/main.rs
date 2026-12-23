use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    match spc::cli::run(spc::cli::Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}
