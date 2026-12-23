//! Project folders on disk: configuration files and the commands that create them.

pub mod config;
pub mod scaffold;

use std::path::Path;

pub const CONFIG_FILE: &str = "config.json";
pub const SCRIPT_FILE: &str = "script.spc";
pub const COSTUMES_DIR: &str = "costumes";
pub const SOUNDS_DIR: &str = "sounds";
pub const OUTPUT_FILE: &str = "project.sb3";

/// Names Scratch gives a special meaning to.
const RESERVED_NAMES: [&str; 5] = ["_random_", "_mouse_", "_edge_", "_myself_", "_stage_"];

/// Fails unless `dir` holds a project.
pub fn require_project(dir: &Path) -> Result<(), String> {
    if dir.join(CONFIG_FILE).is_file() && dir.join(SCRIPT_FILE).is_file() {
        Ok(())
    } else {
        Err(format!("not in a project directory ({CONFIG_FILE} and {SCRIPT_FILE} are required)"))
    }
}

pub fn is_reserved_name(name: &str) -> bool {
    RESERVED_NAMES.contains(&name)
}

/// A sprite name doubles as a folder name inside the project, so it must not be able to name anything else.
pub fn check_sprite_folder_name(name: &str) -> Result<(), String> {
    let problem = if name.is_empty() {
        "is empty"
    } else if name.trim() != name {
        "starts or ends with a space"
    } else if name.starts_with('.') {
        "starts with a dot"
    } else if name.chars().any(|c| c.is_control() || r#"/\:*?"<>|"#.contains(c)) {
        "contains a character that is not allowed in folder names"
    } else if [CONFIG_FILE, SCRIPT_FILE, COSTUMES_DIR, SOUNDS_DIR, OUTPUT_FILE]
        .iter()
        .any(|used| used.eq_ignore_ascii_case(name))
    {
        "is already used by the project itself"
    } else {
        return Ok(());
    };
    Err(format!("invalid sprite name \"{name}\": it {problem}"))
}
