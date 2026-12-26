//! `spc watch`: compiles the project each time one of its files changes.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, SystemTime};

use crate::cli::say;
use crate::imports;
use crate::project::config::{self, ProjectConfig};
use crate::project::{CONFIG_FILE, COSTUMES_DIR, OUTPUT_FILE, SCRIPT_FILE, SOUNDS_DIR, require_project};
use crate::sb3;

/// How long to wait before looking at the files again.
const PAUSE: Duration = Duration::from_millis(250);

/// How long nothing may change before the files count as saved. Some programs write several files, or one in parts.
const SETTLED: Duration = Duration::from_millis(100);

/// When each file has changed, and its size.
type State = BTreeMap<PathBuf, (Option<SystemTime>, u64)>;

/// Only returns if there is no project to start with.
pub fn watch(dir: &Path, has_checks: bool) -> Result<(), String> {
    require_project(dir)?;
    say(format_args!("Watching for changes; press Ctrl+C to stop"));
    loop {
        let paths = watched(dir);
        // From before the files are read, so that no change is missed.
        let before = state(dir, &paths);
        match sb3::build(dir, has_checks) {
            Ok(()) => say(format_args!("Wrote {OUTPUT_FILE}")),
            Err(message) => eprintln!("error: {message}"),
        }
        let after = next_state(dir, &paths, &before);
        let has_changed = |path: &&PathBuf| before.get(*path) != after.get(*path);
        let mut changed: Vec<String> =
            before.keys().chain(after.keys()).filter(has_changed).map(|path| imports::shown(path)).collect();
        changed.sort();
        changed.dedup();
        say(format_args!("\nChanged: {}", changed.join(", ")));
    }
}

/// Waits until something has changed, and nothing does any more.
fn next_state(dir: &Path, paths: &[PathBuf], before: &State) -> State {
    loop {
        sleep(PAUSE);
        let mut now = state(dir, paths);
        while now != *before {
            sleep(SETTLED);
            let next = state(dir, paths);
            if next == now {
                return now;
            }
            now = next;
        }
    }
}

/// The files and folders that the project consists of, also ones that are missing. Their paths start at its folder.
fn watched(dir: &Path) -> Vec<PathBuf> {
    // If there is a mistake in this file, it has to change before anything else matters.
    let sprites = config::read::<ProjectConfig>(&dir.join(CONFIG_FILE)).map_or(Vec::new(), |c| c.sprites);
    let folders: Vec<PathBuf> =
        std::iter::once(PathBuf::new()).chain(sprites.into_iter().map(PathBuf::from)).collect();
    let scripts = folders.iter().map(|folder| folder.join(SCRIPT_FILE)).collect();
    let others = folders
        .iter()
        .flat_map(|folder| [CONFIG_FILE, COSTUMES_DIR, SOUNDS_DIR].map(|name| folder.join(name)));
    others.chain(imports::reachable(dir, scripts)).collect()
}

fn state(dir: &Path, paths: &[PathBuf]) -> State {
    let mut state = State::new();
    let mut add = |path: PathBuf| {
        if let Ok(metadata) = fs::metadata(dir.join(&path)).as_ref()
            && metadata.is_file()
        {
            state.insert(path, (metadata.modified().ok(), metadata.len()));
        }
    };
    for path in paths {
        let Ok(entries) = fs::read_dir(dir.join(path)) else {
            add(path.clone());
            continue;
        };
        for entry in entries.flatten() {
            // Files that programs only need for a moment.
            if !entry.file_name().as_encoded_bytes().starts_with(b".") {
                add(path.join(entry.file_name()));
            }
        }
    }
    state
}
