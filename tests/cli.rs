//! Runs the real binary against projects in temporary folders.

mod common;

use std::collections::BTreeSet;
use std::fs;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;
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

/// The project file, and the names of everything in the archive.
fn read_sb3(dir: &Path) -> (Value, Vec<String>) {
    let mut zip = zip::ZipArchive::new(fs::File::open(dir.join("project.sb3")).unwrap()).unwrap();
    let mut json = String::new();
    zip.by_name("project.json").unwrap().read_to_string(&mut json).unwrap();
    let mut names: Vec<String> = zip.file_names().map(|name| name.unwrap().into_owned()).collect();
    names.sort();
    (serde_json::from_str(&json).unwrap(), names)
}

#[test]
fn a_new_project_with_sprites_compiles() {
    let dir = project();
    let path = dir.path();
    ok(path, &["sprite", "new", "cat"]);
    ok(path, &["sprite", "new", "dog"]);
    fs::write(path.join("script.spc"), "num g = 1;\nfn f() { num t = 2; }\nf();\n").unwrap();
    // Both sprites use the same names, one of which is also taken by a local of the stage.
    let script = "fn f(num n) -> num { num u = n; return u; }\nnum t = f(g) + f(2);\ng = t;\n";
    fs::write(path.join("cat/script.spc"), script).unwrap();
    fs::write(path.join("dog/script.spc"), script).unwrap();
    ok(path, &["build"]);

    let (json, _) = read_sb3(path);
    let targets = json["targets"].as_array().unwrap();
    let names: Vec<_> = targets.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["Stage", "cat", "dog"]);
    let variables = |target: &Value| -> BTreeSet<(String, String)> {
        let map = target["variables"].as_object().unwrap();
        map.iter().map(|(id, v)| (id.clone(), v[0].as_str().unwrap().to_owned())).collect()
    };
    let stage = variables(&targets[0]);
    let mut block_ids = BTreeSet::new();
    for target in targets {
        let blocks = target["blocks"].as_object().unwrap();
        common::dump(blocks);
        assert!(blocks.keys().all(|id| block_ids.insert(id.clone())), "block identifiers repeat");
        let mut used = BTreeSet::new();
        common::references(&target["blocks"], &mut used);
        let own = variables(target);
        assert!(used.iter().all(|v| own.contains(v) || stage.contains(v)), "{used:?}");
        assert!(target["isStage"] == true || used.contains(&("g".into(), "g".into())));
        let stage_names: BTreeSet<_> = stage.iter().map(|(_, name)| name).collect();
        assert!(target["isStage"] == true || own.iter().all(|(_, name)| !stage_names.contains(name)));
    }
    assert!(variables(&targets[1]).is_disjoint(&variables(&targets[2])));
}

#[test]
fn costumes_are_sorted_stored_once_and_reproducible() {
    let dir = project();
    let path = dir.path();
    for name in ["z", "a", "m"] {
        fs::write(path.join(format!("costumes/{name}.svg")), "<svg/>\n").unwrap();
    }
    fs::write(path.join("costumes/ignored.txt"), "").unwrap();
    let config = fs::read_to_string(path.join("config.json")).unwrap();
    fs::write(
        path.join("config.json"),
        config
            .replace("\"costumes\": {", "\"costumes\": { \"m\": { \"pivot_x\": 3, \"pivot_y\": 4.5 },")
            .replace("\"default_costume\": \"backdrop1\"", "\"default_costume\": \"z\""),
    )
    .unwrap();
    ok(path, &[]);
    let (json, files) = read_sb3(path);
    let stage = &json["targets"][0];
    let costumes = stage["costumes"].as_array().unwrap();
    let names: Vec<_> = costumes.iter().map(|c| c["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["backdrop1", "m", "a", "z"]);
    assert_eq!(stage["currentCostume"], 3);
    assert_eq!(costumes[1]["rotationCenterY"], 4.5);
    // `printf '<svg/>\\n' | md5`
    assert_eq!(costumes[1]["md5ext"], "6a22e95e1937740f288601cce8256f09.svg");
    assert_eq!(files.len(), 3);

    let first = fs::read(path.join("project.sb3")).unwrap();
    ok(path, &[]);
    assert_eq!(fs::read(path.join("project.sb3")).unwrap(), first);
}

#[test]
fn a_failed_build_keeps_the_last_output() {
    let dir = project();
    let path = dir.path();
    ok(path, &["sprite", "new", "cat"]);
    ok(path, &[]);
    let before = fs::read(path.join("project.sb3")).unwrap();
    let fails_to_build = |message: &str| {
        fails(path, &[], message);
        assert_eq!(fs::read(path.join("project.sb3")).unwrap(), before);
    };
    fs::write(path.join("cat/script.spc"), "num a = 1;\nnum b = \"x\";\n").unwrap();
    fails_to_build("error: cat/script.spc:2:9: expected num, found str");
    fs::write(path.join("cat/script.spc"), [b'"', 0xff, b'"']).unwrap();
    fails_to_build("cannot read cat/script.spc");
    fs::write(path.join("cat/script.spc"), "").unwrap();

    let config = fs::read_to_string(path.join("cat/config.json")).unwrap();
    for (from, to, message) in [
        ("all around", "sideways", "rotation_style"),
        ("\"layer\": 1", "\"layer\": 0", "layer"),
        ("\"default_costume\": \"costume1\"", "\"default_costume\": \"\"", "default_costume"),
        ("{", "", "invalid config"),
    ] {
        fs::write(path.join("cat/config.json"), config.replacen(from, to, 1)).unwrap();
        fails_to_build(message);
    }
    let leftovers = fs::read_dir(path)
        .unwrap()
        .filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().ends_with(".tmp"));
    assert_eq!(leftovers.count(), 0);
}

#[test]
fn unusual_sprite_lists() {
    let dir = project();
    let path = dir.path();
    let config = fs::read_to_string(path.join("config.json")).unwrap();
    let list = |names: &str| {
        let text = config.replace("\"sprites\": []", &format!("\"sprites\": [{names}]"));
        fs::write(path.join("config.json"), text).unwrap();
    };
    list("\"_mouse_\"");
    ok(path, &[]);
    list("\"..\"");
    fails(path, &[], "not a sprite folder");
    list("\"missing\"");
    fails(path, &[], "cannot read");
}

#[test]
fn building_needs_a_project() {
    let dir = TempDir::new().unwrap();
    fails(dir.path(), &[], "not in a project directory");
    assert!(!dir.path().join("project.sb3").exists());
}
