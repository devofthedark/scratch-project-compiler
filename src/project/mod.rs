//! Project folders on disk: configuration files and the commands that create them.

pub mod config;
pub mod scaffold;

use std::path::{Component, Path};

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

/// Whether a sprite with this name has a folder that belongs to it alone. A name such as ".." does not.
pub fn is_own_folder(name: &str) -> bool {
    let mut components = Path::new(name).components();
    matches!(
        (components.next(), components.next()),
        (Some(Component::Normal(only)), None) if only == name
    ) && !is_used_by_project(name)
}

fn is_used_by_project(name: &str) -> bool {
    [CONFIG_FILE, SCRIPT_FILE, COSTUMES_DIR, SOUNDS_DIR, OUTPUT_FILE]
        .iter()
        .any(|used| used.eq_ignore_ascii_case(name))
}

/// Checks the name of a new sprite, which has to work as a folder name on every system.
pub fn check_sprite_name(name: &str) -> Result<(), String> {
    let problem = if name.is_empty() {
        "is empty"
    } else if name.trim() != name {
        "starts or ends with a space"
    } else if name.starts_with('.') || name.ends_with('.') {
        "starts or ends with a dot"
    } else if name.chars().any(|c| c.is_control() || r#"/\:*?"<>|"#.contains(c)) {
        "contains a character that is not allowed in folder names"
    } else if !is_own_folder(name) {
        "is already used by the project itself"
    } else {
        return Ok(());
    };
    Err(format!("invalid sprite name \"{name}\": it {problem}"))
}
