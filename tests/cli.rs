//! Runs the real binary against projects in temporary folders.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use tempfile::TempDir;

fn spc(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_spc")).args(args).current_dir(dir).output().unwrap()
}

fn ok(dir: &Path, args: &[&str]) {
    let out = spc(dir, args);
    assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
}

fn fails(dir: &Path, args: &[&str], message: &str) {
    let out = spc(dir, args);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{args:?}: {stderr}");
    assert!(stderr.contains(message), "{args:?}: {stderr}");
}

fn project() -> TempDir {
    let dir = TempDir::new().unwrap();
    ok(dir.path(), &["new"]);
    dir
}

#[test]
fn new_creates_missing_folders_and_never_overwrites() {
    let dir = TempDir::new().unwrap();
    ok(dir.path(), &["new", "a/b"]);
    fs::write(dir.path().join("a/b/script.spc"), "num a = 1;").unwrap();
    fails(dir.path(), &["new", "a/b"], "already contains");
    assert_eq!(fs::read_to_string(dir.path().join("a/b/script.spc")).unwrap(), "num a = 1;");
}

#[test]
fn sprites_can_be_created_and_deleted() {
    let dir = project();
    ok(dir.path(), &["sprite", "new", "my cat"]);
    fails(dir.path(), &["sprite", "new", "my cat"], "already exists");
    assert!(dir.path().join("my cat/script.spc").is_file());
    ok(dir.path(), &["sprite", "delete", "my cat"]);
    assert!(!dir.path().join("my cat").exists());
    fails(dir.path(), &["sprite", "delete", "my cat"], "does not exist");
}

#[test]
fn unsafe_sprite_names_are_refused() {
    let dir = project();
    let before = fs::read(dir.path().join("config.json")).unwrap();
    for name in ["", ".", "..", "../x", "a/b", "a\\b", "/tmp/x", " a", "costumes", "Sounds", "config.json"] {
        fails(dir.path(), &["sprite", "new", name], "invalid sprite name");
    }
    fails(dir.path(), &["sprite", "new", "_mouse_"], "reserves");
    assert_eq!(fs::read(dir.path().join("config.json")).unwrap(), before);
}

#[test]
fn a_new_sprite_does_not_take_over_an_existing_folder() {
    let dir = project();
    fs::create_dir(dir.path().join("cat")).unwrap();
    fs::write(dir.path().join("cat/script.spc"), "keep").unwrap();
    fails(dir.path(), &["sprite", "new", "cat"], "already exists");
    assert_eq!(fs::read_to_string(dir.path().join("cat/script.spc")).unwrap(), "keep");
}

#[test]
fn deleting_a_bad_name_from_an_old_project_keeps_the_files() {
    let outer = TempDir::new().unwrap();
    ok(outer.path(), &["new", "p"]);
    let dir = outer.path().join("p");
    let config = fs::read_to_string(dir.join("config.json")).unwrap();
    fs::write(
        dir.join("config.json"),
        config.replace("\"sprites\": []", "\"sprites\": [\"..\", \"costumes\"]"),
    )
    .unwrap();
    ok(&dir, &["sprite", "delete", ".."]);
    ok(&dir, &["sprite", "delete", "costumes"]);
    assert!(dir.join("costumes/backdrop1.svg").is_file());
    assert_eq!(fs::read_to_string(dir.join("config.json")).unwrap(), config);
}

#[test]
fn commands_need_a_project() {
    let dir = TempDir::new().unwrap();
    fails(dir.path(), &["sprite", "new", "cat"], "not in a project directory");
}
