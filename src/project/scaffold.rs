//! `spc new`, `spc sprite new` and `spc sprite delete`.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use super::config::{self, CostumeConfig, ProjectConfig, SpriteConfig};
use super::{CONFIG_FILE, COSTUMES_DIR, SCRIPT_FILE, SOUNDS_DIR, check_sprite_folder_name, is_reserved_name};

/// An empty picture, so a new project compiles before anyone has drawn a costume.
const BLANK_COSTUME: &str = "<svg version=\"1.1\" width=\"2\" height=\"2\" viewBox=\"-1 -1 2 2\" xmlns=\"http://www.w3.org/2000/svg\"></svg>\n";

pub fn new_project(dir: &Path) -> Result<(), String> {
    for name in [CONFIG_FILE, SCRIPT_FILE, COSTUMES_DIR, SOUNDS_DIR] {
        if exists(&dir.join(name)) {
            return Err(format!("{} already contains {name}", dir.display()));
        }
    }
    let (costumes, default_costume) = blank_costume("backdrop1");
    let config = ProjectConfig { costumes, default_costume, ..Default::default() };
    create_folder(dir, &config.default_costume, config::to_text(&config))
}

pub fn new_sprite(project: &Path, name: &str) -> Result<(), String> {
    check_sprite_folder_name(name)?;
    if is_reserved_name(name) {
        return Err(format!("cannot create sprite \"{name}\": Scratch reserves that name"));
    }
    let config_path = project.join(CONFIG_FILE);
    let mut project_config: ProjectConfig = config::read(&config_path)?;
    if project_config.sprites.iter().any(|sprite| sprite == name) {
        return Err(format!("sprite \"{name}\" already exists"));
    }
    let dir = project.join(name);
    if exists(&dir) {
        return Err(format!("cannot create sprite \"{name}\": {} already exists", dir.display()));
    }

    let (costumes, default_costume) = blank_costume("costume1");
    let config = SpriteConfig { name: name.into(), costumes, default_costume, ..Default::default() };
    create_folder(&dir, &config.default_costume, config::to_text(&config))?;
    project_config.sprites.push(name.into());
    config::write(&config_path, &project_config)
}

pub fn delete_sprite(project: &Path, name: &str) -> Result<(), String> {
    let config_path = project.join(CONFIG_FILE);
    let mut project_config: ProjectConfig = config::read(&config_path)?;
    if !project_config.sprites.iter().any(|sprite| sprite == name) {
        return Err(format!("sprite \"{name}\" does not exist"));
    }
    project_config.sprites.retain(|sprite| sprite != name);

    // Older versions could register names such as "..", whose folder is not ours to delete.
    if check_sprite_folder_name(name).is_err() {
        eprintln!("warning: \"{name}\" is not a sprite folder; only removing it from {CONFIG_FILE}");
        return config::write(&config_path, &project_config);
    }
    let dir = project.join(name);
    match fs::remove_dir_all(&dir) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(format!("cannot delete {}: {e}", dir.display())),
        _ => config::write(&config_path, &project_config),
    }
}

/// Writes through a temporary file, so a failure never leaves a half-written or missing file behind.
pub fn write_atomic(path: &Path, contents: &[u8]) -> Result<(), String> {
    let name = path.file_name().expect("callers pass a file path").to_string_lossy();
    let temporary = path.with_file_name(format!(".{name}.{}.tmp", std::process::id()));
    fs::write(&temporary, contents).and_then(|()| fs::rename(&temporary, path)).map_err(|e| {
        let _ = fs::remove_file(&temporary);
        format!("cannot write {}: {e}", path.display())
    })
}

fn blank_costume(name: &str) -> (BTreeMap<String, CostumeConfig>, String) {
    (BTreeMap::from([(name.into(), CostumeConfig::default())]), name.into())
}

fn create_folder(dir: &Path, costume: &str, config: Vec<u8>) -> Result<(), String> {
    let costumes = dir.join(COSTUMES_DIR);
    fs::create_dir_all(&costumes)
        .and_then(|()| fs::create_dir(dir.join(SOUNDS_DIR)))
        .and_then(|()| fs::write(costumes.join(format!("{costume}.svg")), BLANK_COSTUME))
        .and_then(|()| fs::write(dir.join(SCRIPT_FILE), ""))
        .and_then(|()| fs::write(dir.join(CONFIG_FILE), config))
        .map_err(|e| format!("cannot create {}: {e}", dir.display()))
}

/// Unlike `Path::exists`, also true for a dangling symlink.
fn exists(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}
