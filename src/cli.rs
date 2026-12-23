//! Command-line interface.

use std::env;
use std::io::{self, Write};
use std::path::PathBuf;

use clap::{ArgAction, Parser, Subcommand};

use crate::project::{OUTPUT_FILE, require_project, scaffold};
use crate::sb3;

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
    Build,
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
        None | Some(Command::Build) => {
            sb3::build(&here)?;
            say(format_args!("Wrote {OUTPUT_FILE}"));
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

/// Unlike `println!`, does not panic when nobody is reading the output. The work is done by then.
fn say(message: std::fmt::Arguments) {
    let _ = writeln!(io::stdout(), "{message}");
}
