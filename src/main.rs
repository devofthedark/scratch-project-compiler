use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    let cli = spc::cli::Cli::parse();
    match spc::with_large_stack(|| spc::cli::run(cli)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}
