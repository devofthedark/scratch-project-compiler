//! Command-line interface.

use std::env;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use clap::{ArgAction, Parser, Subcommand};

use crate::project::{OUTPUT_FILE, require_project, scaffold};
use crate::{format, sb3, watch};

#[derive(Parser)]
#[command(name = "spc", version, about, disable_version_flag = true)]
pub struct Cli {
    /// Show version information and exit
    #[arg(short = 'v', short_alias = 'V', long, action = ArgAction::Version)]
    version: Option<bool>,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Compile the project in the current directory (the default)
    Build {
        /// Stop the project and show the line when it uses a list item that does not exist, or divides by 0
        #[arg(long)]
        debug: bool,
    },
    /// Look for problems without writing the project file
    Check,
    /// Compile the project again each time one of its files changes
    Watch {
        /// Stop the project and show the line when it uses a list item that does not exist, or divides by 0
        #[arg(long)]
        debug: bool,
    },
    /// Tidy up the spaces and lines of all scripts
    Format {
        /// Change nothing, and fail if a script is not tidy
        #[arg(long)]
        check: bool,
    },
    /// Create a new project
    New {
        /// The directory to create the project in
        #[arg(default_value = ".")]
        directory: PathBuf,
    },
    /// Manage project sprites
    Sprite {
        #[command(subcommand)]
        command: SpriteCommand,
    },
}

#[derive(Subcommand)]
enum SpriteCommand {
    /// Create a new sprite
    New {
        /// The name of the sprite
        name: String,
    },
    /// Delete a sprite and its folder
    Delete {
        /// The name of the sprite
        name: String,
    },
}

/// Runs a parsed command. The error is a message ready to show to the user.
pub fn run(cli: Cli) -> Result<(), String> {
    let here = env::current_dir().map_err(|e| format!("cannot find the current directory: {e}"))?;
    match cli.command {
        None => build(&here, false),
        Some(Command::Build { debug }) => build(&here, debug),
        Some(Command::Check) => {
            sb3::check(&here)?;
            say(format_args!("Found no errors"));
            Ok(())
        }
        Some(Command::Watch { debug }) => watch::watch(&here, debug),
        Some(Command::Format { check }) => {
            let changed = format::format_project(&here, !check)?;
            if check && !changed.is_empty() {
                return Err(format!("not tidy: {}; run \"spc format\" to change that", changed.join(", ")));
            }
            for path in &changed {
                say(format_args!("Formatted {path}"));
            }
            if changed.is_empty() {
                say(format_args!("All scripts are tidy"));
            }
            Ok(())
        }
        Some(Command::New { directory }) => {
            scaffold::new_project(&here.join(&directory))?;
            say(format_args!("Created a project in {}", directory.display()));
            Ok(())
        }
        Some(Command::Sprite { command }) => {
            require_project(&here)?;
            match command {
                SpriteCommand::New { name } => {
                    scaffold::new_sprite(&here, &name)?;
                    say(format_args!("Created sprite {name}"));
                }
                SpriteCommand::Delete { name } => {
                    scaffold::delete_sprite(&here, &name)?;
                    say(format_args!("Deleted sprite {name}"));
                }
            }
            Ok(())
        }
    }
}

fn build(dir: &Path, has_checks: bool) -> Result<(), String> {
    sb3::build(dir, has_checks)?;
    say(format_args!("Wrote {OUTPUT_FILE}"));
    Ok(())
}

/// Unlike `println!`, does not panic when nobody is reading the output. The work is done by then.
pub fn say(message: std::fmt::Arguments) {
    let _ = writeln!(io::stdout(), "{message}");
}
