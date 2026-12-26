//! Runs the real binary against projects in temporary folders.

mod common;

use std::collections::BTreeSet;
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use serde_json::{Value, json};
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
    for name in ["_mouse_", "_stage_"] {
        fails(dir.path(), &["sprite", "new", name], "reserves");
    }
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
    fs::write(path.join("script.spc"), "num g = 1;\nfn f() { num t = 2; }\non started { f(); }\n").unwrap();
    // Both sprites use the same names, one of which is also taken by a local of the stage.
    let script = "fn f(num n) -> num { num u = n; return u; }\non started { num t = f(g) + f(2); g = t; }\n";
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
        assert!(target["isStage"] == true || used.contains(&(".:g".into(), "g".into())));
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
    fails_to_build("error: cat/script.spc:1:2: this character cannot be read; save the file as UTF-8");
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
    ok(path, &["sprite", "delete", "missing"]);
    ok(path, &["sprite", "new", "cat"]);
    list("\"cat\", \"cat\"");
    fails(path, &[], "more than once");
}

#[test]
fn sprite_settings_reach_the_output() {
    let dir = project();
    let path = dir.path();
    ok(path, &["sprite", "new", "cat"]);
    // With a byte order mark, as some editors write it.
    let config = "\u{feff}{\"default_costume\": \"costume1\", \"starting_x\": 1.5, \"starting_y\": -2, \
        \"starting_rotation\": 45, \"layer\": 3.0, \"volume\": 40, \"size\": 60, \"visible\": false, \
        \"draggable\": true, \"rotation_style\": \"don't rotate\"}";
    fs::write(path.join("cat/config.json"), config).unwrap();
    ok(path, &[]);
    let (json, _) = read_sb3(path);
    let expected = json!({
        "name": "cat", "isStage": false, "x": 1.5, "y": -2.0, "direction": 45.0, "layerOrder": 3, "volume": 40.0,
        "size": 60.0, "visible": false, "draggable": true, "rotationStyle": "don't rotate", "currentCostume": 0,
    });
    for (key, value) in expected.as_object().unwrap() {
        assert_eq!(json["targets"][1][key], *value, "{key}");
    }
    assert_eq!(json["meta"]["semver"], "3.0.0");
    assert_eq!(json["targets"][0]["volume"], 100);
    assert_eq!(json["targets"][0]["layerOrder"], 0);
    fs::write(path.join("cat/config.json"), config.replace("3.0", "3.5")).unwrap();
    fails(path, &[], "whole number");
}

#[test]
fn only_needed_variables_are_created() {
    let dir = project();
    let path = dir.path();
    fs::write(path.join("script.spc"), "num a = 1;\nfn f() { a = 2; }\non started { f(); }\n").unwrap();
    ok(path, &[]);
    let stage = &read_sb3(path).0["targets"][0];
    assert_eq!(stage["variables"], json!({ ".:a": ["a", 1] }));
    assert_eq!(stage["lists"], json!({}));
}

#[test]
fn new_does_not_take_over_an_existing_output() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("project.sb3"), "mine").unwrap();
    fails(dir.path(), &["new"], "already contains project.sb3");
}

#[test]
fn deleting_another_spelling_of_a_sprite_keeps_its_files() {
    let dir = project();
    let path = dir.path();
    ok(path, &["sprite", "new", "cat"]);
    if !path.join("CAT").exists() {
        return; // This file system tells them apart.
    }
    let config = fs::read_to_string(path.join("config.json")).unwrap();
    fs::write(path.join("config.json"), config.replace("\"cat\"", "\"cat\", \"Cat\"")).unwrap();
    ok(path, &["sprite", "delete", "Cat"]);
    assert!(path.join("cat/script.spc").is_file());
    assert_eq!(fs::read_to_string(path.join("config.json")).unwrap(), config);
}

/// A picture in one color.
fn picture(width: u32, height: u32, format: image::ImageFormat) -> Vec<u8> {
    let mut data = std::io::Cursor::new(Vec::new());
    image::RgbImage::from_pixel(width, height, image::Rgb([200, 30, 30]))
        .write_to(&mut data, format)
        .unwrap();
    data.into_inner()
}

#[test]
fn png_and_jpg_costumes_are_packaged() {
    use image::ImageFormat::{Jpeg, Png};
    let dir = project();
    let path = dir.path();
    fs::remove_file(path.join("costumes/backdrop1.svg")).unwrap();
    // `spc new` gave this name a pivot of 0, which means the middle here.
    fs::write(path.join("costumes/backdrop1.png"), picture(100, 50, Png)).unwrap();
    fs::write(path.join("costumes/beach.JPEG"), picture(960, 720, Jpeg)).unwrap();
    fs::write(path.join("costumes/huge.jpg"), picture(1920, 1080, Jpeg)).unwrap();
    fs::write(path.join("costumes/liar.png"), picture(10, 10, Jpeg)).unwrap();
    fs::write(path.join("costumes/pivot.png"), picture(1920, 1080, Png)).unwrap();
    fs::write(path.join("costumes/vector.svg"), "<svg viewBox=\"10 0 480 360\"/>").unwrap();
    fs::write(path.join("costumes/unknown.svg"), "<svg/>").unwrap();
    let config = fs::read_to_string(path.join("config.json")).unwrap();
    let pivot = "\"costumes\": { \"pivot\": { \"pivot_x\": 100, \"pivot_y\": 0 },";
    fs::write(path.join("config.json"), config.replace("\"costumes\": {", pivot)).unwrap();
    fs::write(path.join("script.spc"), "on started { switch_backdrop(\"beach\"); }\n").unwrap();
    let out = spc(path, &[]);
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stderr), "");

    let text = |value: &Value| value.as_str().unwrap().to_owned();
    let (json, files) = read_sb3(path);
    let costumes = json["targets"][0]["costumes"].as_array().unwrap();
    let found: Vec<_> = costumes
        .iter()
        .map(|costume| {
            let file = format!("{}.{}", text(&costume["assetId"]), text(&costume["dataFormat"]));
            assert_eq!(costume["md5ext"], file);
            assert!(files.contains(&file), "{file}");
            let center =
                [&costume["rotationCenterX"], &costume["rotationCenterY"]].map(|n| n.as_f64().unwrap());
            (
                text(&costume["name"]),
                text(&costume["dataFormat"]),
                costume["bitmapResolution"].as_i64(),
                center,
            )
        })
        .collect();
    let entry =
        |name: &str, format: &str, resolution, center| (name.into(), format.into(), resolution, center);
    let expected = [
        entry("backdrop1", "png", Some(1), [50.0, 25.0]),
        entry("pivot", "png", Some(2), [50.0, 0.0]),
        entry("beach", "jpg", Some(2), [480.0, 360.0]),
        entry("huge", "png", Some(2), [480.0, 270.0]),
        entry("liar", "jpg", Some(1), [5.0, 5.0]),
        entry("unknown", "svg", None, [0.0, 0.0]),
        entry("vector", "svg", None, [250.0, 180.0]),
    ];
    assert_eq!(found, expected);
}

#[test]
fn pictures_that_cannot_be_used_are_reported() {
    let dir = project();
    let path = dir.path();
    fs::write(path.join("costumes/dance.gif"), "GIF89a").unwrap();
    let out = spc(path, &[]);
    assert!(out.status.success());
    let warnings = String::from_utf8_lossy(&out.stderr);
    assert!(
        warnings.contains("dance.gif is left out, because costumes are SVG, PNG or JPG files"),
        "{warnings}"
    );

    fs::write(path.join("costumes/web.jpg"), "RIFF\0\0\0\0WEBPVP8 ").unwrap();
    fails(path, &[], "web.jpg is not a PNG or JPG picture; open it in a picture editor and save it as PNG");
    fs::remove_file(path.join("costumes/web.jpg")).unwrap();
    fs::write(path.join("costumes/backdrop1.png"), picture(1, 1, image::ImageFormat::Png)).unwrap();
    fails(path, &[], "would both be called \"backdrop1\"; rename one of them");
}

#[test]
fn costumes_with_another_spelling() {
    let dir = project();
    let path = dir.path();
    fs::rename(path.join("costumes/backdrop1.svg"), path.join("costumes/backdrop1.SVG")).unwrap();
    ok(path, &[]);
    assert_eq!(read_sb3(path).0["targets"][0]["costumes"].as_array().unwrap().len(), 1);
    let config = fs::read_to_string(path.join("config.json")).unwrap();
    let default = "\"default_costume\": \"backdrop1\"";
    fs::write(path.join("config.json"), config.replace(default, "\"default_costume\": \"\"")).unwrap();
    fails(path, &[], "default_costume is not set; choose one of: \"backdrop1\"");
    fs::write(path.join("config.json"), config.replace("\"backdrop1\": {", "\"gone\": {")).unwrap();
    fails(path, &[], "lists costume \"gone\"");
}

#[cfg(unix)]
#[test]
fn writing_follows_links_and_keeps_permissions() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let outer = TempDir::new().unwrap();
    ok(outer.path(), &["new", "p"]);
    let path = outer.path().join("p");
    fs::rename(path.join("config.json"), outer.path().join("shared.json")).unwrap();
    fs::set_permissions(outer.path().join("shared.json"), fs::Permissions::from_mode(0o600)).unwrap();
    symlink("../shared.json", path.join("config.json")).unwrap();
    symlink("../out.sb3", path.join("project.sb3")).unwrap();
    ok(&path, &[]);
    ok(&path, &["sprite", "new", "cat"]);
    assert!(fs::read(outer.path().join("out.sb3")).unwrap().starts_with(b"PK"));
    assert!(path.join("project.sb3").is_symlink() && path.join("config.json").is_symlink());
    let shared = outer.path().join("shared.json");
    assert!(fs::read_to_string(&shared).unwrap().contains("\"cat\""));
    assert_eq!(shared.metadata().unwrap().permissions().mode() & 0o777, 0o600);

    // A new file takes the old one's place, so there is never a half-written one.
    fs::hard_link(outer.path().join("out.sb3"), outer.path().join("old.sb3")).unwrap();
    let before = fs::read(outer.path().join("old.sb3")).unwrap();
    ok(&path, &[]);
    assert_eq!(fs::read(outer.path().join("old.sb3")).unwrap(), before);
    assert_ne!(fs::read(outer.path().join("out.sb3")).unwrap(), before);

    // A config that cannot be written: nothing is left half done.
    fs::set_permissions(&shared, fs::Permissions::from_mode(0o400)).unwrap();
    fails(&path, &["sprite", "new", "dog"], "cannot write");
    assert!(!path.join("dog").exists());
    fails(&path, &["sprite", "delete", "cat"], "cannot write");
    assert!(path.join("cat/script.spc").is_file());
}

#[test]
fn a_closed_output_is_not_an_error() {
    let dir = project();
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let mut command = Command::new(env!("CARGO_BIN_EXE_spc"));
    assert!(command.current_dir(dir.path()).stdout(writer).status().unwrap().success());
}

#[test]
fn building_needs_a_project() {
    let dir = TempDir::new().unwrap();
    fails(dir.path(), &[], "not in a project directory");
    assert!(!dir.path().join("project.sb3").exists());
}

/// Scratch only tells upper and lower case apart in names, so there is a sprite for that. See `letters`.
#[test]
fn comparing_texts_adds_a_hidden_sprite() {
    let dir = project();
    let path = dir.path();
    ok(path, &["sprite", "new", "cat"]);
    let build = |script: &str| {
        fs::write(path.join("cat/script.spc"), script).unwrap();
        let out = spc(path, &[]);
        assert!(out.status.success());
        (read_sb3(path).0, String::from_utf8(out.stderr).unwrap())
    };
    let (json, _) =
        build("on started { ask_wait(\"?\"); if (answer() == \"7\" || \"A\" == \"a\") { show_sprite(); } }");
    assert_eq!(json["targets"].as_array().unwrap().len(), 2);
    assert_eq!((&json["targets"][0]["lists"], &json["targets"][1]["layerOrder"]), (&json!({}), &json!(1)));

    let (json, warnings) =
        build("on started { if (answer() == \"a\" && touching(\"dog\")) { show_sprite(); } }");
    let targets = json["targets"].as_array().unwrap();
    let [stage, cat, letters] = &targets[..] else { panic!("{} targets", targets.len()) };
    assert_eq!((&letters["visible"], &letters["blocks"]), (&json!(false), &json!({})));
    assert_eq!((&cat["layerOrder"], &letters["layerOrder"]), (&json!(2), &json!(1)));
    let mut used = BTreeSet::new();
    common::references(&cat["blocks"], &mut used);
    let lists = stage["lists"].as_object().unwrap();
    assert_eq!(lists.len(), 3);
    for (id, list) in lists {
        assert!(used.contains(&(id.clone(), list[0].as_str().unwrap().into())), "{id}: {used:?}");
    }
    // Changing the case only takes lists.
    let (json, _) = build("on started { say(to_uppercase(answer())); }");
    assert_eq!(json["targets"].as_array().unwrap().len(), 2);
    let lists = json["targets"][0]["lists"].as_object().unwrap();
    assert_eq!(lists.keys().collect::<Vec<_>>(), [".:all letters", ".:capital letters"]);
    let (json, _) = build("on started { say(to_lowercase(answer())); }");
    assert_eq!(json["targets"][0]["lists"].as_object().unwrap().len(), 1);

    // The script did not create it, so it would only be confusing here.
    assert!(warnings.contains("there is no sprite \"dog\"; the project has \"cat\"\n"), "{warnings}");
}

#[test]
fn messages_reach_every_target() {
    let dir = project();
    let path = dir.path();
    ok(path, &["sprite", "new", "cat"]);
    fs::write(path.join("script.spc"), "let score = -1.5;\non received(\"go\") { score = 1; }\n").unwrap();
    fs::write(path.join("cat/script.spc"), "let seen = true;\non started { send(\"Go\"); }\n").unwrap();
    let out = spc(path, &[]);
    assert!(out.status.success() && out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    let json = read_sb3(path).0;
    let (stage, cat) = (&json["targets"][0], &json["targets"][1]);
    // Both spellings are the same message, and only the stage has the list of messages.
    let messages = json!({ "message:go": "go", "message:on started": "on started" });
    assert_eq!((&stage["broadcasts"], &cat["broadcasts"]), (&messages, &json!({})));
    assert_eq!(stage["variables"], json!({ ".:score": ["score", -1.5] }));
    assert_eq!(cat["variables"], json!({ "cat:seen": ["seen", true] }));
    let blocks = cat["blocks"].as_object().unwrap();
    let send = blocks.values().find(|block| block["opcode"] == "event_broadcast").unwrap();
    assert_eq!(send["inputs"]["BROADCAST_INPUT"], json!([1, [11, "Go", "message:go"]]));

    // Without a variable to set first, there is no need to wait.
    fs::write(path.join("script.spc"), "on received(\"go\") { }\n").unwrap();
    ok(path, &[]);
    assert_eq!(read_sb3(path).0["targets"][0]["broadcasts"], json!({ "message:go": "go" }));
}

#[test]
fn unused_functions_are_reported() {
    let dir = project();
    let path = dir.path();
    ok(path, &["sprite", "new", "cat"]);
    let script = "fn twice(num n) -> num { return n * 2; }\n\
        fn show(num n) { say(n); }\n\
        fn hop() [stdcall] { __scratch_stdcall_hook_void(\"motion_ifonedgebounce\"); }\n\
        fn inner() { show(1); }\n\
        fn outer() { inner(); }\n\
        fn again() { again(); }\n\
        on started { show(twice(2)); }\n";
    fs::write(path.join("cat/script.spc"), script).unwrap();
    let out = spc(path, &[]);
    assert!(out.status.success());
    let warnings = String::from_utf8_lossy(&out.stderr);
    for (place, name) in [("4:4", "inner"), ("5:4", "outer"), ("6:4", "again")] {
        let warning = format!(
            "warning: cat/script.spc:{place}: no `on` block uses `{name}`, so it is left out of the project"
        );
        assert!(warnings.contains(&warning), "{warnings}");
    }
    // `twice` is used, but copied, and `hop` never has a block of its own.
    assert_eq!(warnings.matches("warning:").count(), 3, "{warnings}");
    let blocks = &read_sb3(path).0["targets"][1]["blocks"];
    let blocks = blocks.as_object().unwrap().values();
    assert_eq!(blocks.filter(|block| block["opcode"] == "procedures_definition").count(), 1);
}

/// Compiles a project with these scripts for the stage and two sprites, and returns the first line of each problem.
fn problems(stage: &str, cat: &str, dog: &str) -> Vec<String> {
    let dir = project();
    let path = dir.path();
    fs::write(path.join("script.spc"), stage).unwrap();
    for (name, script) in [("cat", cat), ("dog", dog)] {
        ok(path, &["sprite", "new", name]);
        fs::write(path.join(name).join("script.spc"), script).unwrap();
    }
    let out = spc(path, &[]);
    let output = String::from_utf8_lossy(&out.stderr);
    let problems = output
        .lines()
        .filter(|line| ["error: ", "warning: ", "hint: "].iter().any(|kind| line.starts_with(kind)));
    problems.map(str::to_owned).collect()
}

/// The functions of the stage are compiled for each sprite too, but their problems are in the stage's script.
#[test]
fn problems_in_functions_of_the_stage_are_reported_there() {
    let far = "/".repeat(400);
    // Used by a sprite, by nothing, and by both.
    let stage = "fn a() { b(); } fn c() { }\n";
    let stage = format!("fn b() {{ }} {stage}");
    assert_eq!(
        problems(&stage, "on started { a(); }", ""),
        ["warning: script.spc:1:31: no `on` block uses `c`, so it is left out of the project"]
    );
    // One that hides the stage's does not use it.
    assert_eq!(
        problems("fn a() { }", "fn a() { }\non started { a(); }", ""),
        ["warning: script.spc:1:4: no `on` block uses `a`, so it is left out of the project"]
    );
    // Nothing is reported in the sprite, whose script is shorter than the stage's.
    let stage = format!(
        "// {far}\nstruct Point {{ num x; num y; }}\nPoint[] all = [Point(1, 2)];\n\
         fn moved(Point p) -> Point {{ return Point(p.x + 1, p.y); }}\n\
         fn hurt() {{ let p = all[0]; p.x = 1; moved(p); send(\"hurt\"); }}\n"
    );
    let found = problems(&stage, "on started { hurt(); moved(all[0]); }", "on started { hurt(); }");
    let places: Vec<&str> = found.iter().map(|line| line.split(": ").nth(1).unwrap()).collect();
    assert_eq!(places, ["script.spc:5:38", "cat/script.spc:1:22", "script.spc:5:53"], "{found:?}");
    // Once, even if several sprites use it.
    let stage = format!("// {far}\n{SUM}");
    let found = problems(
        &stage,
        &format!("{MOVING} on clicked {{ say(sum(300)); }}"),
        "on clicked { say(sum(300)); }",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with("hint: script.spc:2:4: `sum` only calculates"), "{found:?}");
    // Each sprite needs the sound, but not the stage.
    let stage = format!("// {far}\nfn beep() {{ play_sound(\"pop\"); }}\n");
    assert_eq!(
        problems(&stage, "on started { beep(); }", ""),
        ["warning: script.spc:2:24: there is no sound \"pop\"; cat/sounds has no WAV or MP3 files"]
    );
    assert_eq!(problems(&stage, "", "").len(), 2);
    // The same goes for costumes, which the stage does not have.
    let stage = format!("// {far}\nfn dress() {{ switch_costume(\"hat\"); }}\n");
    let found = problems(&stage, "on started { dress(); }", "");
    assert_eq!(found.len(), 1, "{found:?}");
    let warning = "warning: script.spc:2:29: there is no costume \"hat\"; cat/costumes has ";
    assert!(found[0].starts_with(warning), "{found:?}");
    assert_eq!(
        problems(&stage, "", ""),
        ["warning: script.spc:2:4: no `on` block uses `dress`, so it is left out of the project"]
    );
}

#[test]
fn functions_of_the_stage_fit_with_those_of_a_sprite() {
    let error = |stage: &str, sprite: &str| problems(stage, sprite, "").remove(0);
    let shared = "the stage's script declares it, and shares it with every sprite";
    assert_eq!(
        error("fn Point(num x) { }", "struct Point { num x; }"),
        format!("error: cat/script.spc:1:8: there is a function `Point`: {shared}")
    );
    assert_eq!(
        error("fn show(num x) { }", "on started { show(\"a\"); }"),
        "error: cat/script.spc:1:14: function `show(str)` does not exist; there is `show(num)`; use `num(...)` to turn \
         text into a number"
    );
    // Too large only shows once something uses it, which can be a sprite.
    let mut stage = format!(
        "// {}\nfn f0(num n) -> num [stdcall] {{ return __scratch_stdcall_hook_return(\"operator_add\", \"NUM1\", n, \"NUM2\", n); }}\n",
        "/".repeat(400)
    );
    for n in 1..20 {
        stage += &format!(
            "fn f{n}(num n) -> num [stdcall] {{ return __scratch_stdcall_hook_return(\"operator_add\", \"NUM1\", f{0}(n), \"NUM2\", f{0}(n)); }}\n",
            n - 1
        );
    }
    stage += "fn all() { let x = f19(1); }\nfn more() { all(); }";
    assert_eq!(
        error(&stage, "on started { more(); }"),
        "error: cat/script.spc:1:14: the [stdcall] functions used here expand to too many blocks"
    );
}

/// There is a custom block for each list, but only one function in the script.
#[test]
fn problems_in_functions_that_take_lists_are_reported_once() {
    let stage = "struct Point { num x; num y; }\nPoint[] a = []; Point[] b = [];\n\
        fn change(Point[] all) { let p = all[0]; p.x = 1; }\n\
        fn unused(Point[] all) { }\n\
        fn sum(Point[] all, num n) -> num { let t = 0; for (let i = 0; i < n; i++) { t += all[i].x; } return t; }\n\
        fn first(Point[] all) -> Point { return all[0]; }\n\
        fn take(Point[] all) -> Point { let p = all[0]; remove(all, 0); return p; }\n\
        on started { change(a); change(b); first(a); take(a); let n = sum(a, 300) + sum(b, 300); }\n";
    let found = problems(stage, MOVING, "");
    let expected = [
        "warning: script.spc:4:4: no `on` block uses `unused`",
        "warning: script.spc:8:36: `first` only works out a struct",
        "warning: script.spc:3:42: `p` is a copy of `all[...]`",
        "hint: script.spc:5:4: `sum` only calculates",
    ];
    assert_eq!(found.len(), expected.len(), "{found:?}");
    for (found, expected) in found.iter().zip(expected) {
        assert!(found.starts_with(expected), "{found}");
    }
}

/// Only a call that is a statement of its own throws away what the function returns.
#[test]
fn lists_that_functions_return_are_used() {
    let stage = "struct Bag { num[] items; }\nfn bag() -> Bag { return Bag([1]); }\nfn rows() -> num[][] { return [[1]]; }\n\
        on started { let b = bag(); b = bag(); let n = length(bag().items); let r = rows()[0]; }\n\
        on clicked { bag(); rows(); }\n";
    let warning = |place: &str, name: &str| {
        format!(
            "warning: script.spc:{place}: `{name}` only works out a value, which is not used here; store it in a \
             variable, as in `p = {name}(...)`"
        )
    };
    assert_eq!(problems(stage, "", ""), [warning("5:14", "bag"), warning("5:21", "rows")]);
}

/// A loop through a list works with copies of the items.
#[test]
fn changes_to_items_in_a_loop_are_lost() {
    let stage = "struct Enemy { num hp; str name; }\nEnemy[] all = [Enemy(1, \"a\")]; Enemy[][] waves = [[Enemy(1, \"b\")]];\n\
        on started { for (let e in all) { e.hp -= 1; } let f = waves[0][0]; f.hp = 2; }\n";
    let found = problems(stage, "", "");
    let expected = [
        "warning: script.spc:3:35: `e` is a copy of `all[...]`, and nothing uses this change to it; to change \
         the item itself, write `for (ref e in all)`",
        "warning: script.spc:3:69: `f` is a copy of `waves[...][...]`, and nothing uses this change to it; to keep \
         the change, add `waves[...][...] = f;` after it",
    ];
    assert_eq!(found, expected);
}

/// Functions can call each other in a circle, and be declared in any order.
#[test]
fn circles_that_nothing_uses_are_reported() {
    let stage = "on started { a(1); }\nfn a(num n) { if (n > 0) { b(n - 1); } }\nfn b(num n) { a(n); }\n\
        fn c() { d(); }\nfn d() { c(); }\n";
    let warning = |line: u32, name: &str| {
        format!("warning: script.spc:{line}:4: no `on` block uses `{name}`, so it is left out of the project")
    };
    assert_eq!(problems(stage, "", ""), [warning(4, "c"), warning(5, "d")]);
}

/// Structs do nothing in Scratch, but one that is forgotten looks like it does.
#[test]
fn structs_that_nothing_uses_are_reported() {
    let warning = |place: &str, name: &str| format!("warning: {place}: nothing uses the struct `{name}`");
    let stage = "struct A { num x; }\nstruct B { A a = A(1); }\nstruct C { num x; }\nstruct D { num x; }\n\
        struct E { num x; }\nstruct F { num x; }\nstruct G { D[] all = [D(1)]; num n; }\n\
        fn f(C c) { let n = c.x; }\non started { f(C(1)); let e = E(1).x; F[] all = []; }\n";
    // The one in `B` and `G` is only needed if they are.
    let unused = ["A", "B", "D", "G"].map(|name| {
        let line = stage.lines().position(|line| line.contains(&format!("struct {name}"))).unwrap() + 1;
        warning(&format!("script.spc:{line}:8"), name)
    });
    assert_eq!(problems(stage, "", ""), unused);
    // Sprites can use the stage's, and have their own.
    assert_eq!(problems(stage, "B b = B();", "on started { let n = G(n: 1); }"), [] as [&str; 0]);
    let sprite = "struct H { A a; }\nstruct I { A a; }\non started { let i = I(A(1)); }";
    let found = problems(stage, sprite, "");
    let [a, b, d, g] = unused;
    assert!(!found.contains(&a), "{found:?}");
    assert_eq!(found, [b, d, g, warning("cat/script.spc:1:8", "H")]);
}

/// The blocks of a function of the stage are only in the sprites that use it.
#[test]
fn functions_of_the_stage_are_only_added_where_they_are_used() {
    let dir = project();
    let path = dir.path();
    ok(path, &["sprite", "new", "cat"]);
    ok(path, &["sprite", "new", "dog"]);
    let stage = "fn ask() { for (let i = 0; i < 3; i++) { sleep(1); } }\nfn other() { ask(); }\non started { other(); }";
    fs::write(path.join("script.spc"), stage).unwrap();
    fs::write(
        path.join("cat/script.spc"),
        "fn ask() { for (let i = 0; i < 2; i++) { sleep(1); } } on started { ask(); other(); }",
    )
    .unwrap();
    fs::write(path.join("dog/script.spc"), "on started { say(1); }").unwrap();
    let out = spc(path, &[]);
    assert!(out.status.success() && out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    let json = read_sb3(path).0;
    let blocks = |target: usize| {
        let blocks = json["targets"][target]["blocks"].as_object().unwrap().values();
        let blocks = blocks.filter_map(|block| block["mutation"]["proccode"].as_str().map(str::to_owned));
        blocks.collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>()
    };
    assert_eq!(blocks(1), ["ask", "ask()", "other"]);
    assert_eq!(blocks(2), [""; 0]);
}

/// Structs are copied, so calling a function that returns the changed one is not enough.
#[test]
fn structs_that_are_not_used_are_reported() {
    let dir = project();
    let path = dir.path();
    let script = "struct Point { num x; num y; }\n\
        Point last = Point(0, 0);\n\
        fn moved(Point p) -> Point { return Point(p.x + random(1, 9), p.y); }\n\
        fn turned(Point p) -> Point { let q = p; for (let i = 0; i < 3; i++) { q = moved(q); } return q; }\n\
        fn next() -> Point { last.x++; return last; }\n\
        fn twice() -> Point { next(); return next(); }\n\
        fn asked() -> Point { return Point(ask_number(\"x\"), 0); }\n\
        fn cleared() -> Point { erase_all(); return Point(0, 0); }\n\
        fn waited() -> Point { wait_until(mouse_down()); return last; }\n\
        fn number(num n) -> num { return n; }\n\
        on started {\n\
        let p = Point(1, 2); p = moved(p); number(1);\n\
        next(); twice(); asked(); cleared(); waited();\n\
        moved(p);\n\
        for (let i = 0; i < 3; i++) { if (i == 1) { p = turned(p); } else { turned(p); } }\n\
        }\n";
    fs::write(path.join("script.spc"), script).unwrap();
    let out = spc(path, &[]);
    let warnings = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{warnings}");
    for (place, name) in [("14:1", "moved"), ("15:69", "turned")] {
        let warning = format!(
            "warning: script.spc:{place}: `{name}` only works out a struct, which is not used here; store it in a \
             variable, as in `p = {name}(...)`"
        );
        assert!(warnings.contains(&warning), "{warnings}");
    }
    // The other functions do something else too.
    assert_eq!(warnings.matches("warning:").count(), 2, "{warnings}");
}

/// A function that takes a copy with `ref` could do anything with it.
#[test]
fn copies_that_functions_change_are_used() {
    let stage = |body: &str| {
        format!(
            "struct Enemy {{ num hp; str name; }} Enemy[] all = [Enemy(2, \"b\")]; Enemy boss = Enemy(1, \"a\");\n\
             fn hurt(ref Enemy e) {{ e.hp -= 1; }}\n\
             fn lost(ref Enemy e) {{ let c = e; c.hp = 1; e.hp = 2; }}\n\
             on started {{ {body} }}\n"
        )
    };
    let lost = "warning: script.spc:3:35: `c` is a copy of `e`, and nothing uses this change to it; to keep the \
        change, add `e = c;` after it";
    assert_eq!(problems(&stage("let e = all[0]; e.hp = 1; hurt(e); lost(e); lost(boss);"), "", ""), [lost]);
    let after = "warning: script.spc:4:48: `e` is a copy of `all[...]`, and nothing uses this change to it; to keep \
        the change, add `all[...] = e;` after it";
    assert_eq!(problems(&stage("let e = all[0]; lost(e); hurt(e); e.hp = 3;"), "", ""), [lost, after]);
}

/// The same goes for structs with lists in them, which are set in another way.
#[test]
fn changes_to_copies_of_structs_with_lists_are_reported() {
    let stage = |body: &str| {
        format!(
            "struct Bag {{ num[] items; num gold; }} Bag bag = Bag([], 1);\n\
             on started {{ {body} }}\n"
        )
    };
    let lost = "warning: script.spc:2:27: `b` is a copy of `bag`, and nothing uses this change to it; to keep the \
        change, add `bag = b;` after it";
    assert_eq!(problems(&stage("let b = bag; b.gold = 2;"), "", ""), [lost]);
    let nothing: [&str; 0] = [];
    assert_eq!(problems(&stage("let b = bag; b.gold = 2; bag = b;"), "", ""), nothing);
    // This only starts from some of the same values.
    assert_eq!(problems(&stage("let b = Bag([], bag.gold); b.gold = 2;"), "", ""), nothing);
}

/// Functions return copies, too.
#[test]
fn changes_to_copies_that_functions_return_are_reported() {
    let functions = "fn item(num i) -> Enemy { return all[i]; }\n\
        fn weakest(Enemy[] list) -> Enemy { let best = list[0]; let other = best; \
        for (let i = 1; i < length(list); i++) { if (list[i].hp < best.hp) { best = list[i]; } } return best; }\n\
        fn again() -> Enemy { return item(0); }\n\
        fn or_none(bool b) -> Enemy { if (b) { return Enemy(0, Point(0)); } return all[0]; }\n\
        fn the_boss() -> Enemy { return boss; }\n\
        fn same(Enemy e) -> Enemy { return e; }\n\
        fn place(num i) -> Point { return all[i].pos; }\n\
        fn hurt(Enemy e) -> Enemy { let c = e; c.hp -= 1; return c; }\n\
        fn hit(ref Enemy e) { e.hp -= 1; }\n\
        fn hurt_by_ref(num i) -> Enemy { let c = all[i]; hit(c); return c; }\n\
        fn new() -> Enemy { Enemy[] made = [Enemy(1, Point(1))]; return made[0]; }\n";
    let stage = |body: &str| {
        format!(
            "struct Point {{ num x; }} struct Enemy {{ num hp; Point pos; }}\n\
             Enemy[] all = []; Enemy boss = Enemy(1, Point(1));\n{functions}on started {{ {body} }}\n"
        )
    };
    // Without the ones about functions that this script does not use.
    let warnings = |body: &str| -> Vec<String> {
        let found = problems(&stage(body), "", "");
        found.into_iter().filter(|line| line.contains("copy")).collect()
    };
    let item = |name: &str| {
        format!(
            "warning: script.spc:14:40: `e` is a copy that `{name}` returned, and nothing uses this change to it; \
             to change the item itself, let `{name}` return its number instead"
        )
    };
    for (call, name) in
        [("item(0)", "item"), ("weakest(all)", "weakest"), ("again()", "again"), ("or_none(true)", "or_none")]
    {
        let start = format!("let e = {call};");
        assert_eq!(warnings(&format!("{start:<26}e.hp = 1;")), [item(name)], "{call}");
        assert_eq!(warnings(&format!("{start:<26}e.hp = 1; all[0] = e;")), [""; 0], "{call}");
    }
    assert_eq!(warnings("let e = place(0);         e.x = 1;"), [item("place")]);
    assert_eq!(warnings("let e = item(0).pos;      e.x = 1;"), [item("item")]);
    for (call, name) in [("the_boss()", "the_boss"), ("same(boss)", "same")] {
        let expected = item(name).replace(
            &format!("to change the item itself, let `{name}` return its number instead"),
            "to keep the change, store `e` again after it",
        );
        let start = format!("let e = {call};");
        assert_eq!(warnings(&format!("{start:<26}e.hp = 1;")), [expected], "{call}");
    }
    // These are something new.
    for call in ["hurt(boss)", "hurt_by_ref(0)", "new()"] {
        assert_eq!(warnings(&format!("let e = {call}; e.hp = 1;")), [""; 0], "{call}");
    }
}

/// Checking a changed copy looks like it works, but the original stays as it was.
#[test]
fn changes_to_copies_that_are_only_checked_are_reported() {
    let functions = "fn hurt(ref Enemy e) { e.hp -= 1; }\nfn is_dead(num hp) -> bool { return hp <= 0; }\n";
    let stage = |body: &str| {
        format!(
            "struct Point {{ num x; }} struct Enemy {{ num hp; Point pos; str name; }}\n\
             Enemy[] all = []; Enemy boss = Enemy(1, Point(1), \"a\"); num n = 0;\n{functions}on started {{ {body} }}\n"
        )
    };
    let with_sprite = |body: &str, sprite: &str| -> Vec<String> {
        let found = problems(&stage(body), sprite, "");
        found.into_iter().filter(|line| line.contains("copy")).collect()
    };
    let warnings = |body: &str| with_sprite(body, "");
    let expected = |column: usize, copy: &str, original: &str| {
        [format!(
            "warning: script.spc:5:{column}: `{copy}` is a copy of `{original}`, so this change to it does not reach \
             the original; to keep the change, add `{original} = {copy};` after it"
        )]
    };
    let item = expected(30, "e", "all[...]");
    for body in [
        "let e = all[0]; e.hp -= 5; if (e.hp <= 0) { remove(all, 0); }",
        "let e = all[0]; e.hp -= 5; if (is_dead(e.hp)) { n = 1; }",
        "let e = all[0]; e.hp = e.hp - 5; if (e.hp <= 0) { n = e.pos.x; }",
        "let e = all[0]; e.hp -= 5; if (n > 0) { n = 1; } else if (e.hp <= 0) { n = 2; }",
    ] {
        assert_eq!(warnings(body), item, "{body}");
    }
    assert_eq!(
        warnings("let p = boss.pos; p.x += 5; if (p.x > 9) { n = 1; }"),
        expected(32, "p", "boss.pos")
    );
    let every = "for (let i = 0; i < length(all); i++) { let e = all[i]; e.hp--; if (e.hp <= 0) { n++; } }";
    assert_eq!(warnings(every), expected(70, "e", "all[...]"));

    let checked = "let e = all[0]; e.hp -= 5; if (e.hp <= 0) { n = 1; }";
    for body in [
        // The original gets the new value, or another one somewhere.
        format!("{checked} all[0] = e;"),
        format!("{checked} all[0].hp = e.hp;"),
        format!("{checked} all[0].hp -= 5;"),
        format!("{checked} }} on clicked {{ all[0].hp = 3;"),
        format!("{checked} }} on clicked {{ hurt(all[0]);"),
        format!("{checked} }} on clicked {{ all[1].hurt();"),
        // Something else uses it.
        format!("{checked} n = e.hp;"),
        format!("{checked} hurt(e);"),
        format!("{checked} let other = e; n = other.hp;"),
        // These count down from the original.
        "let e = all[0]; while (e.hp > 0) { e.hp -= 1; }".into(),
        "let e = all[0]; e.hp -= 1; while (e.hp > 0) { e.hp -= 1; }".into(),
        // Not a copy of something that stays.
        "let a = Enemy(1, Point(1), \"a\"); let e = a; e.hp -= 5; if (e.hp <= 0) { n = 1; }".into(),
    ] {
        assert_eq!(warnings(&body), [""; 0], "{body}");
    }
    // Sprites can change what belongs to the stage, and the other way around.
    assert_eq!(with_sprite(checked, "on started { let a = all[0]; }"), item);
    assert_eq!(with_sprite(checked, "on started { all[0].hp = 1; }"), [""; 0]);
    assert_eq!(with_sprite(checked, "on started { hurt(all[0]); }"), [""; 0]);
    let sprite = "on started { let e = all[0]; e.hp -= 5; if (e.hp <= 0) { say(\"\" + str(e.hp)); } }";
    let found = with_sprite("", sprite);
    assert_eq!(found, [item[0].replace("script.spc:5:30", "cat/script.spc:1:30")]);
    assert_eq!(with_sprite("all[0].hp = 1;", sprite), [""; 0]);
}

/// Setting a variable to a struct copies it, so changing a field of the variable is not enough.
#[test]
fn changes_to_copies_that_nothing_uses_are_reported() {
    let dir = project();
    let path = dir.path();
    let warnings = |functions: &str, body: &str| {
        let script = format!(
            "struct Point {{ num x; num y; }} struct Enemy {{ num hp; Point pos; str name; }}\n\
             Enemy[] all = [Enemy(3, Point(1, 2), \"a\")]; Enemy boss = Enemy(5, Point(1, 2), \"b\"); num n = 0;\n\
             {functions}\n\
             on started {{ {body} }}\n"
        );
        fs::write(path.join("script.spc"), script).unwrap();
        let out = spc(path, &[]);
        let output = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(out.status.success(), "{output}");
        let warnings = output.lines().filter(|line| line.starts_with("warning: "));
        warnings.map(|line| line.trim_start_matches("warning: script.spc:").to_owned()).collect::<Vec<_>>()
    };
    let lost = |place: &str, copy: &str, original: &str, hint: &str| {
        [format!(
            "{place}: `{copy}` is a copy of `{original}`, and nothing uses this change to it; to keep the change, {hint}"
        )]
    };
    let item = |place: &str| lost(place, "e", "all[...]", "add `all[...] = e;` after it");
    // Reading it before the change does not help, and one warning for each copy is enough.
    let body = "let e = all[0]; if (e.hp > 0) { e.hp -= 1; e.name += \"!\"; }";
    assert_eq!(warnings("", body), item("4:46"));
    // Every round makes a new copy.
    let body = "for (let i = 0; i < length(all); i++) { let e = all[i]; if (e.hp > 0) { e.hp--; } }";
    assert_eq!(warnings("", body), item("4:86"));
    assert_eq!(warnings("", "let e = all[0]; e.pos.x = 1; n = e.pos.y;"), item("4:30"));
    assert_eq!(warnings("", "let e = all[0]; e.hp = 1; e = all[0]; n = e.hp;"), item("4:30"));
    let body = "let p = all[0].pos; p.x = 1;";
    assert_eq!(warnings("", body), lost("4:34", "p", "all[...].pos", "add `all[...].pos = p;` after it"));
    let body = "let p = boss.pos; p.x *= 2; n = boss.pos.x;";
    assert_eq!(warnings("", body), lost("4:32", "p", "boss.pos", "add `boss.pos = p;` after it"));
    let function = "fn hurt(Enemy e) { let hurt = e; hurt.hp -= 1; n++; }";
    let hint = "return `hurt` from the function";
    assert_eq!(warnings(function, "hurt(boss);"), lost("3:34", "hurt", "e", hint));

    let function = "fn hurt(Enemy e) -> Enemy { let hurt = e; hurt.hp -= 1; return hurt; }";
    for body in [
        "let e = all[0]; e.hp -= 1; all[0] = e;",
        "let e = all[0]; e.hp -= 1; all[0].hp = e.hp;",
        "let e = all[0]; e.hp -= 1; if (e == boss) { n = 1; }",
        // The next round reads it.
        "let e = all[0]; while (e.hp > 0) { e.hp -= 1; }",
        "let e = all[0]; while (true) { e.hp -= 1; if (n == 0) { break; } } n = e.hp;",
        "let e = all[0]; for (let i = 0; i < e.hp; i++) { if (i == 1) { e.hp -= 1; continue; } }",
        "for (let p = boss.pos; p.x < 9; p.x++) { }",
        "let e = all[0]; e.hp = 2; if (n == 0) { e = boss; } n = e.hp;",
        // Not a copy of something that should change.
        "let p = Point(1, 2); p.x = 5;",
        "let e = hurt(boss); e.hp = 1;",
        // Other scripts can see this one.
        "boss = all[0]; boss.hp = 5;",
    ] {
        assert_eq!(warnings(function, &format!("{body} all[0] = hurt(all[0]);")), [""; 0], "{body}");
    }
}

/// The functions that `spc` suggests `[no_refresh]` for, if these are the scripts of the stage and a sprite.
fn hints(stage: &str, sprite: &str) -> Vec<String> {
    let dir = project();
    let path = dir.path();
    ok(path, &["sprite", "new", "cat"]);
    fs::write(path.join("script.spc"), stage).unwrap();
    fs::write(path.join("cat/script.spc"), sprite).unwrap();
    let out = spc(path, &[]);
    let output = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{output}");
    let hints = output.lines().filter(|line| line.starts_with("hint: "));
    hints.map(|line| line.split('`').nth(1).unwrap().to_owned()).collect()
}

const MOVING: &str = "on started { while (true) { move_steps(1); } }\n";
const SUM: &str = "fn sum(num n) -> num { let t = 0; for (let i = 0; i < n; i++) { t += i; } return t; }\n";

#[test]
fn slow_calculations_get_a_hint() {
    let dir = project();
    let path = dir.path();
    ok(path, &["sprite", "new", "cat"]);
    fs::write(path.join("script.spc"), format!("{SUM}on started {{ let a = sum(9); }}\n")).unwrap();
    fs::write(path.join("cat/script.spc"), MOVING).unwrap();
    let out = spc(path, &[]);
    let output = String::from_utf8_lossy(&out.stderr);
    let hint = "hint: script.spc:1:4: `sum` only calculates, but waits for the screen in every round while something \
                moves; write `[no_refresh]` before its `{` to make it faster\n";
    assert!(output.starts_with(hint), "{output}");

    let sum = |functions: &str, body: &str| {
        hints("", &format!("{SUM}{functions}on started {{ {body} }}\n{MOVING}"))
    };
    // Only the outermost calculation needs it.
    let twice = "fn twice(num n) -> num { return sum(n) + sum(n); }\n";
    assert_eq!(sum(twice, "let a = twice(9);"), ["twice"]);
    assert_eq!(sum(twice, "let a = twice(9) + sum(1);"), ["sum", "twice"]);
    let show = "fn show(num n) { say(sum(n)); }\n";
    assert_eq!(sum(show, "show(9);"), ["sum"]);
    let fib = "fn fib(num n) -> num { if (n < 2) { return n; } return fib(n - 1) + fib(n - 2); }\n";
    assert_eq!(sum(fib, "let a = fib(9);"), ["fib"]);
    let halve = "fn halve(num n) -> num { let left = n; while (left > 1) { left = floor(left / 2); } return left; }\n";
    assert_eq!(sum(halve, "let a = halve(9);"), ["halve"]);
}

#[test]
fn hints_need_something_that_keeps_moving() {
    let use_sum = format!("{SUM}on started {{ let a = sum(9); }}\n");
    let with = |other: &str| hints("", &format!("{use_sum}{other}"));
    assert_eq!(with(""), [""; 0]);
    assert_eq!(with("on started { while (true) { move_steps(1); sleep(0.1); } }"), [""; 0]);
    assert_eq!(with("on started { move_steps(1); }"), [""; 0]);
    assert_eq!(with("on started { let c = 0; while (true) { c++; } }"), [""; 0]);
    let at_once = "fn jump() [no_refresh] { for (let i = 0; i < 9; i++) { move_steps(1); } }\n";
    assert_eq!(with(&format!("{at_once}on clicked {{ jump(); }}")), [""; 0]);
    assert_eq!(with(&format!("{at_once}on clicked {{ while (true) {{ jump(); }} }}")), ["sum"]);
    assert_eq!(
        with("on clicked { while (true) { for (let i = 0; i < 9; i++) { move_steps(1); } sleep(1); } }"),
        ["sum"]
    );
    assert_eq!(with("on clicked { while (true) { glide_to(0, 0, 1); glide_to(9, 9, 1); } }"), ["sum"]);
    // One script does not slow itself down, but the one of another clone does.
    let same = "while (true) { move_steps(1); let a = sum(9); }";
    assert_eq!(hints("", &format!("{SUM}on started {{ {same} }}")), [""; 0]);
    assert_eq!(hints("", &format!("{SUM}on cloned {{ {same} }}")), ["sum"]);
}

#[test]
fn functions_that_show_their_progress_get_no_hint() {
    let count = "fn count() { for (let i = 0; i < 99; i++) { done = i; } }\non started { count(); }\n";
    let with = |other: &str| hints("", &format!("let done = 0;\n{count}{MOVING}{other}"));
    assert_eq!(with(""), ["count"]);
    assert_eq!(with("on clicked { say(done); }"), [""; 0]);
    assert_eq!(with("fn show() { say(done); }\non clicked { show(); }"), [""; 0]);
    // Also if the script that shows it uses the function too.
    assert_eq!(with("on clicked { count(); say(done); }"), [""; 0]);
    // Every sprite can see the variables of the stage.
    assert_eq!(hints("let done = 0;", &format!("{count}{MOVING}")), [""; 0]);
    assert_eq!(hints(&format!("let done = 0;\n{count}"), MOVING), [""; 0]);
    // A display on the stage shows it too, also for a list.
    assert_eq!(with("on clicked { show(done); }"), [""; 0]);
    assert_eq!(with("fn reveal() { show(done); }\non clicked { reveal(); }"), [""; 0]);
    assert_eq!(with("on clicked { hide(done); }"), ["count"]);
    let shown_list = count.replace("done = i;", "add(items, i);") + "on clicked { show(items); }\n";
    assert_eq!(hints("num[] items = [];", &format!("{shown_list}{MOVING}")), [""; 0]);
    // It does not matter if a variable changes once at the end, or if another script could see a list that is half done.
    let once = count.replace("done = i; }", "} done = 1;").replace("{ }", "{ let k = i; }");
    assert_eq!(hints("let done = 0;", &format!("{once}{MOVING}")), ["count"]);
    let list = count.replace("done = i;", "add(items, i);");
    assert_eq!(hints("num[] items = [];", &format!("{list}{MOVING}")), ["count"]);
}

#[test]
fn functions_that_could_wait_get_no_hint() {
    let with = |function: &str, call: &str| {
        hints("", &format!("let ready = false;\n{function}\non started {{ {call} }}\n{MOVING}"))
    };
    for body in [
        "while (!ready) { }",
        "let rounds = 0; while (!ready) { rounds++; }",
        "while (!mouse_down()) { }",
        "for (let i = 0; i < 30; i++) { }",
        "for (let i = 0; i < 9; i++) { say(i); }",
        "for (let i = 0; i < 9; i++) { sleep(0.1); }",
        "let x = 0; while (x < 9) { x = mouse_x(); }",
        "while (true) { ready = true; if (ready) { return; } }",
        "if (!ready) { f(); }",
        "wait_until(ready);",
        "let once = 1;",
    ] {
        assert_eq!(with(&format!("fn f() {{ {body} }}"), "f();"), [""; 0], "{body}");
    }
    let at_once = SUM.replace("-> num {", "-> num [no_refresh] {");
    assert_eq!(with(&at_once, "let a = sum(9);"), [""; 0]);
    let outer = format!("{SUM}fn outer() [no_refresh] {{ let a = sum(9); }}");
    assert_eq!(with(&outer, "outer();"), [""; 0]);
    assert_eq!(with(SUM, "let a = pow(2, 9);"), [""; 0]);
}

#[test]
fn misspelled_messages_are_reported() {
    let dir = project();
    let path = dir.path();
    ok(path, &["sprite", "new", "cat"]);
    fs::write(path.join("script.spc"), "on received(\"game ovr\") { }\n").unwrap();
    fs::write(path.join("cat/script.spc"), "on started {\n    send(\"game over\");\n}\n").unwrap();
    let out = spc(path, &[]);
    assert!(out.status.success());
    let warnings = String::from_utf8_lossy(&out.stderr);
    assert!(warnings.contains("warning: script.spc:1:13: \"game ovr\" is never sent"), "{warnings}");
    let sent = "warning: cat/script.spc:2:10: \"game over\" is sent, but no `on received(...)` waits for it";
    assert!(warnings.contains(sent), "{warnings}");
}

#[test]
fn sounds_are_packaged() {
    let dir = project();
    let path = dir.path();
    ok(path, &["sprite", "new", "cat"]);
    let wav = b"RIFF\x04\0\0\0WAVE";
    fs::write(path.join("sounds/pop.WAV"), wav).unwrap();
    fs::write(path.join("sounds/again.wav"), wav).unwrap();
    fs::write(path.join("sounds/._pop.wav"), "").unwrap();
    fs::write(path.join("sounds/license.txt"), "").unwrap();
    fs::write(path.join("cat/sounds/meow.mp3"), b"\0\0\xff\xfb\x90").unwrap();
    fs::write(path.join("cat/sounds/purr.mp3"), b"ID3").unwrap();
    fs::write(path.join("script.spc"), "on started { play_sound(\"pop\"); play_sound(1); }\n").unwrap();
    let script = "fn play(str name) { play_sound(name); }\non started { play(\"x\"); play_sound_and_wait(\"meow\"); }\n";
    fs::write(path.join("cat/script.spc"), script).unwrap();
    let out = spc(path, &[]);
    assert!(out.status.success() && out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));

    let (json, files) = read_sb3(path);
    let sounds = |target: usize| -> Vec<(String, String)> {
        let sounds = json["targets"][target]["sounds"].as_array().unwrap();
        let text = |value: &Value| value.as_str().unwrap().to_owned();
        for sound in sounds {
            let file = format!("{}.{}", text(&sound["assetId"]), text(&sound["dataFormat"]));
            assert_eq!(sound["md5ext"], file);
            assert!(files.contains(&file), "{file} is missing");
        }
        sounds.iter().map(|sound| (text(&sound["name"]), text(&sound["dataFormat"]))).collect()
    };
    let named = |name: &str, format: &str| (name.to_owned(), format.to_owned());
    assert_eq!(sounds(0), [named("again", "wav"), named("pop", "wav")]);
    assert_eq!(sounds(1), [named("meow", "mp3"), named("purr", "mp3")]);
    // The project, one empty costume, one file for both WAVs, and the two MP3s.
    assert_eq!(files.len(), 5);

    // Git does not keep empty folders.
    fs::remove_dir_all(path.join("cat/sounds")).unwrap();
    ok(path, &[]);
    assert_eq!(read_sb3(path).0["targets"][1]["sounds"], json!([]));
}

#[test]
fn sounds_that_would_not_play_are_reported() {
    let dir = project();
    let path = dir.path();
    ok(path, &["sprite", "new", "cat"]);
    fs::write(path.join("cat/sounds/meow.wav"), b"RIFF\x04\0\0\0WAVE").unwrap();
    // The start of an AAC file and of an M4A file.
    fs::write(path.join("cat/sounds/aac.mp3"), b"\xff\xf1\x50").unwrap();
    fs::write(path.join("cat/sounds/m4a.wav"), b"\0\0\0\x1cftypM4A ").unwrap();
    fs::write(path.join("cat/sounds/purr.ogg"), "OggS").unwrap();
    fs::write(path.join("script.spc"), "on started { play_sound(\"meow\"); }\n").unwrap();
    fs::write(path.join("cat/script.spc"), "on started {\n    play_sound_and_wait(\"Meow\");\n}\n").unwrap();
    let out = spc(path, &[]);
    assert!(out.status.success());
    let warnings = String::from_utf8_lossy(&out.stderr);
    for expected in [
        "aac.mp3 is not a real MP3 file",
        "m4a.wav is not a real WAV file",
        "purr.ogg is left out, because Scratch only plays WAV and MP3 files",
        "warning: script.spc:1:25: there is no sound \"meow\"; sounds has no WAV or MP3 files",
        "warning: cat/script.spc:2:25: there is no sound \"Meow\"; ",
        " has \"aac\", \"m4a\", \"meow\"",
    ] {
        assert!(warnings.contains(expected), "{expected}\n{warnings}");
    }
    assert_eq!(warnings.matches("warning: ").count(), 5, "{warnings}");

    fs::write(path.join("cat/sounds/meow.mp3"), "ID3").unwrap();
    fails(path, &[], "would both be called \"meow\"; rename one of them");
}

#[test]
fn misspelled_names_are_reported() {
    let dir = project();
    let path = dir.path();
    ok(path, &["sprite", "new", "cat"]);
    ok(path, &["sprite", "new", "dog"]);
    fs::write(path.join("costumes/night.svg"), "<svg/>").unwrap();
    // A sprite does not have the costumes of another one.
    fs::write(path.join("dog/costumes/sit.svg"), "<svg/>").unwrap();
    let script = "on started {\n    create_clone_of(\"Cat\");\n    switch_backdrop_and_wait(\"nigth\");\n    num x = x_of(\"bird\");\n}\n\
                  on backdrop(\"2\") { }\n";
    fs::write(path.join("script.spc"), script).unwrap();
    let script = "fn sit() {\n    switch_costume(\"sit\");\n}\n\
                  on started { sit(); move_to(\"dgo\"); if (touching(\"_random_\")) { point_towards(\"\"); } }\n";
    fs::write(path.join("cat/script.spc"), script).unwrap();
    let out = spc(path, &[]);
    assert!(out.status.success());
    let warnings = String::from_utf8_lossy(&out.stderr);
    let found: Vec<_> = warnings.lines().filter(|line| line.starts_with("warning: ")).collect();
    let sprites = "the project has \"cat\", \"dog\"";
    let expected = [
        format!("script.spc:2:21: there is no sprite \"Cat\"; {sprites}"),
        "script.spc:3:30: there is no backdrop \"nigth\"; costumes has \"backdrop1\", \"night\"".into(),
        format!("script.spc:4:18: there is no sprite \"bird\"; {sprites}"),
        "script.spc:6:13: there is no backdrop \"2\"; costumes has \"backdrop1\", \"night\"".into(),
        "cat/script.spc:2:20: there is no costume \"sit\"; cat/costumes has \"costume1\"".into(),
        format!("cat/script.spc:4:29: there is no sprite \"dgo\"; {sprites}"),
        format!("cat/script.spc:4:50: there is no sprite \"_random_\"; {sprites}"),
        format!("cat/script.spc:4:79: there is no sprite \"\"; {sprites}"),
    ];
    assert_eq!(found, expected.map(|warning| format!("warning: {warning}")));

    ok(path, &["sprite", "delete", "cat"]);
    ok(path, &["sprite", "delete", "dog"]);
    let out = spc(path, &[]);
    let warnings = String::from_utf8_lossy(&out.stderr);
    assert!(warnings.contains("there is no sprite \"Cat\"; the project has no sprites"), "{warnings}");
}

/// Everything that Scratch understands, and names that are only known when the project runs.
#[test]
fn valid_names_are_not_reported() {
    let dir = project();
    let path = dir.path();
    ok(path, &["sprite", "new", "my cat"]);
    ok(path, &["sprite", "new", "dog"]);
    fs::write(path.join("costumes/night.svg"), "<svg/>").unwrap();
    fs::write(path.join("my cat/sounds/pop.wav"), b"RIFF\x04\0\0\0WAVE").unwrap();
    let script = "on started {\n\
        switch_backdrop(\"night\"); switch_backdrop(\"next backdrop\"); switch_backdrop(\"previous backdrop\");\n\
        switch_backdrop(\"random backdrop\"); switch_backdrop(\"2\"); switch_backdrop(7);\n\
        create_clone_of(\"my cat\");\n}\n\
        on backdrop(\"Night\") { }\n";
    fs::write(path.join("script.spc"), script).unwrap();
    let script = "fn follow(str name) { point_towards(name); }\n\
        on started {\n\
        move_to(\"dog\"); move_to(\"_mouse_\"); move_to(\"_random_\"); move_to_mouse(); move_to_random();\n\
        glide_to(\"_mouse_\", 1); glide_to_mouse(1); glide_to_random(1);\n\
        point_towards(\"_mouse_\"); point_towards(\"_random_\"); point_towards_mouse(); point_towards(\"my cat\");\n\
        let a = touching(\"_mouse_\") || touching(\"_edge_\") || touching_mouse() || touching_edge() || touching(\"dog\");\n\
        let b = distance_to(\"_mouse_\") + distance_to_mouse() + volume_of(\"_stage_\") + x_of(\"dog\");\n\
        create_clone(); create_clone_of(\"_myself_\"); switch_backdrop(\"night\");\n\
        switch_costume(\"costume1\"); switch_costume(\"next costume\"); switch_costume(\"previous costume\");\n\
        switch_costume(\"1\"); switch_costume(1); play_sound(\"pop\"); play_sound(\"1\");\n\
        follow(\"bird\"); move_to(\"do\" + \"g\");\n}\n";
    fs::write(path.join("my cat/script.spc"), script).unwrap();
    let out = spc(path, &[]);
    assert!(out.status.success() && out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
}

/// Scratch loads the extensions that a project lists.
#[test]
fn extensions_are_listed() {
    let dir = project();
    let path = dir.path();
    ok(path, &["sprite", "new", "cat"]);
    ok(path, &["build"]);
    assert_eq!(read_sb3(path).0["extensions"], serde_json::json!([]));

    let tempo =
        "fn set_tempo(num n) [stdcall] { __scratch_stdcall_hook_void(\"music_setTempo\", \"TEMPO\", n); }\n";
    fs::write(path.join("script.spc"), format!("{tempo}on started {{ set_tempo(60); erase_all(); }}\n"))
        .unwrap();
    fs::write(path.join("cat/script.spc"), "on started { pen_down(); }\n").unwrap();
    ok(path, &["build"]);
    assert_eq!(read_sb3(path).0["extensions"], serde_json::json!(["music", "pen"]));

    fs::write(path.join("script.spc"), "on started { pen_down(); }\n").unwrap();
    fails(path, &["build"], "`pen_down` only works in the script of a sprite");
}

/// A display has one place and style, which the scripts have to agree on.
#[test]
fn displays_have_the_settings_of_the_scripts() {
    let dir = project();
    let path = dir.path();
    ok(path, &["sprite", "new", "cat"]);
    let stage = "let score = 0; num[] items = [];\n\
        fn place() { show(items, x: 0, y: 0, width: 90, height: 70); }\n\
        on started { show(score); place(); }\n";
    fs::write(path.join("script.spc"), stage).unwrap();
    let cat = "let hp = 1; on started { place(); show(score, x: -240, y: 180, large: true); show(hp, min: 1, max: 5); }\n";
    fs::write(path.join("cat/script.spc"), cat).unwrap();
    ok(path, &["build"]);
    let json = read_sb3(path).0;
    let monitors = json["monitors"].as_array().unwrap();
    let find = |id: &str| monitors.iter().find(|monitor| monitor["id"] == id).unwrap();
    let items = find(".:items");
    assert_eq!([&items["x"], &items["y"], &items["width"], &items["height"]], [240, 180, 90, 70]);
    assert_eq!(items["mode"], "list");
    let score = find(".:score");
    assert_eq!([&score["x"], &score["y"]], [0, 0]);
    assert_eq!(score["mode"], "large");
    let hp = find("cat:hp");
    assert!(hp["x"].is_null() && hp["y"].is_null());
    assert_eq!([&hp["sliderMin"], &hp["sliderMax"]], [1, 5]);
    assert_eq!([&hp["mode"], &hp["isDiscrete"]], [&"slider".into(), &serde_json::Value::Bool(true)]);

    let stage = "let score = 0; on started { show(score, x: 0, y: 0); }";
    let cat = "\non started { show(score, x: 0, y: 1); }";
    let expected = "error: cat/script.spc:2:14: `score` looks different in script.spc:1, but a display always stays the same; \
                    write the settings only once";
    assert_eq!(problems(stage, cat, ""), [expected]);
}

/// Only a project that prints something has the list for it, which the green flag clears before anything runs.
#[test]
fn what_is_printed_is_on_the_stage() {
    let dir = project();
    let path = dir.path();
    ok(path, &["sprite", "new", "cat"]);
    let build = |script: &str, args: &[&str]| {
        fs::write(path.join("cat/script.spc"), script).unwrap();
        ok(path, args);
        read_sb3(path).0
    };
    let list = ".:debug output";
    let json = build("on started { print(1); }", &["build"]);
    assert_eq!(json["targets"][0]["lists"][list], json!(["debug output", []]));
    assert_eq!(json["targets"][1]["lists"], json!({}));
    let monitor = &json["monitors"][0];
    assert_eq!([&monitor["id"], &monitor["spriteName"]], [&json!(list), &Value::Null]);
    let sizes = ["x", "y", "width", "height"].map(|key| &monitor[key]);
    assert_eq!(sizes, [0, 200, 480, 160]);
    let stage: Vec<&Value> = json["targets"][0]["blocks"].as_object().unwrap().values().collect();
    assert!(stage.iter().any(|block| block["opcode"] == "data_deletealloflist"), "{stage:?}");

    let script = "num[] a = [1]; on clicked { let i = 1; a[i] = 2; }";
    for (args, has_checks) in [(&["build"][..], false), (&["build", "--debug"], true), (&[], false)] {
        let json = build(script, args);
        assert_eq!(json["targets"][0]["lists"].get(list).is_some(), has_checks, "{args:?}");
        assert_eq!(json.to_string().contains("cat/script.spc:1"), has_checks, "{args:?}");
    }
}

/// Scratch can only show the variables and lists that the project has a display for.
#[test]
fn shown_variables_have_a_hidden_display() {
    let dir = project();
    let path = dir.path();
    ok(path, &["sprite", "new", "cat"]);
    let stage = "let score = 0; let other = 0; num[] items = []; on started { show(score); hide(other); }\n";
    fs::write(path.join("script.spc"), stage).unwrap();
    let cat = "let hp = 1; fn unused() { show(other); } on started { show(hp); show(score); show(items); }\n";
    fs::write(path.join("cat/script.spc"), cat).unwrap();
    ok(path, &["build"]);
    let json = read_sb3(path).0;
    let monitors = json["monitors"].as_array().unwrap();
    let found: Vec<_> = monitors
        .iter()
        .map(|monitor| {
            assert_eq!(monitor["visible"], false);
            // Scratch then looks for a free place.
            assert!(monitor["x"].is_null() && monitor["y"].is_null());
            (
                monitor["id"].as_str().unwrap(),
                monitor["opcode"].as_str().unwrap(),
                monitor["spriteName"].as_str(),
            )
        })
        .collect();
    let expected = [
        (".:items", "data_listcontents", None),
        (".:score", "data_variable", None),
        ("cat:hp", "data_variable", Some("cat")),
    ];
    assert_eq!(found, expected);
    // The identifiers are those of the variables.
    assert!(json["targets"][0]["variables"][".:score"].is_array());
    assert!(json["targets"][0]["lists"][".:items"].is_array());
    assert!(json["targets"][1]["variables"]["cat:hp"].is_array());
}

/// The green flag resets variables, but not these. Scratch only sends the ones to its servers that the project marks.
#[test]
fn cloud_variables_are_marked() {
    let dir = project();
    let path = dir.path();
    ok(path, &["sprite", "new", "cat"]);
    let stage = "cloud num best = 3; keep let runs = 4; on started { runs++; }\n";
    fs::write(path.join("script.spc"), stage).unwrap();
    fs::write(path.join("cat/script.spc"), "on started { best = 5; }\n").unwrap();
    ok(path, &["build"]);
    let json = read_sb3(path).0;
    let expected =
        serde_json::json!({ ".:\u{2601} best": ["\u{2601} best", 3, true], ".:runs": ["runs", 4] });
    assert_eq!(json["targets"][0]["variables"], expected);
    let blocks = json["targets"][1]["blocks"].as_object().unwrap();
    let set = blocks.values().find(|block| block["opcode"] == "data_setvariableto").unwrap();
    assert_eq!(set["fields"]["VARIABLE"], serde_json::json!(["\u{2601} best", ".:\u{2601} best"]));
    // Nothing is left to reset, so the green flag can start both scripts right away.
    assert_eq!(json["targets"][0]["broadcasts"], serde_json::json!({}));
}

/// The scripts are compiled one by one, so this is only clear for the whole project.
#[test]
fn values_of_messages_have_to_fit() {
    let taking = "on received(\"hit\", num damage, str by) { let text = by + str(damage); }\n";
    let first = |stage: &str, cat: &str, dog: &str| problems(stage, cat, dog).into_iter().next();
    let error = |place: &str, message: &str| Some(format!("error: {place}: {message}"));
    assert_eq!(first(taking, "on started { send(\"Hit\", 5, \"bat\"); }", ""), None);
    // A script that does not need the values can leave them out.
    assert_eq!(first(taking, "on started { send(\"hit\", 5, \"bat\"); }", "on received(\"hit\") { }"), None);
    assert_eq!(
        first(taking, "\non started { send(\"hit\"); }", ""),
        error(
            "cat/script.spc:2:19",
            "this sends \"hit\" with no values, but `on received` in script.spc:1 takes `num` and `str`"
        )
    );
    assert_eq!(
        first("on started { send(\"hit\", \"bat\", 5); }", "", &format!("\n{taking}")),
        error(
            "script.spc:1:19",
            "this sends \"hit\" with `str` and `num`, but `on received` in dog/script.spc:2 takes `num` and `str`"
        )
    );
    assert_eq!(
        first(taking, "on started { send(\"hit\", 1, \"\"); }", "on received(\"hit\", num damage) { }"),
        error(
            "dog/script.spc:1:13",
            "this takes `num` from \"hit\", but `on received` in script.spc:1 takes `num` and `str`"
        )
    );
    // Each sprite can have its own struct with the same name.
    let point = |fields: &str| format!("struct Point {{ {fields} }}\n");
    let send = point("num x; num y;") + "on started { send(\"go\", Point(1, 2)); }\n";
    let take = |fields: &str| point(fields) + "on received(\"go\", Point to) { say(str(to.x)); }\n";
    assert_eq!(first("", &send, &take("num x; num y;")), None);
    assert_eq!(
        first("", &send, &take("num x; str y;")),
        error(
            "cat/script.spc:2:19",
            "the structs that come with \"go\" have other fields than in dog/script.spc:2"
        )
    );
    // A function of the stage is only checked where it is.
    let stage = format!("fn hit() {{ send(\"hit\", 1); }}\n{taking}");
    assert_eq!(problems(&stage, "on started { hit(); }", "").len(), 1);
}

#[test]
fn messages_with_computed_names_can_fit_several_blocks() {
    let send = |name: &str| format!("on started {{ let i = 1; let who = \"a\"; send({name}); }}\n");
    let level = "on received(\"Level 1\") { }\n";
    assert_eq!(problems(&send("\"level \" + str(i)"), level, "on received(\"level 2\") { }"), [""; 0]);
    assert_eq!(problems(&send("who"), level, ""), [""; 0]);
    assert_eq!(problems(&send("who + \"el \" + str(i)"), level, ""), [""; 0]);
    assert_eq!(problems(&send("\"le\" + who + \"l \" + str(i) + who"), level, ""), [""; 0]);
    let alone = [
        "warning: script.spc:1:45: no `on received(...)` waits for a message with a name like this",
        "warning: cat/script.spc:1:13: \"Level 1\" is never sent",
    ];
    assert_eq!(problems(&send("\"levels \" + str(i)"), level, ""), alone);
    assert_eq!(problems(&send("str(i) + \" level\""), level, ""), alone);
    assert_eq!(
        problems("on started { send(\"go\", 1); }", "on received(\"go\") { }", ""),
        ["warning: script.spc:1:19: nothing uses the values that come with \"go\"; to get them, write \
          `on received(\"go\", num value)`"]
    );
}

/// They belong to the stage, whoever sends and receives them.
#[test]
fn values_of_messages_are_variables_of_the_stage() {
    let dir = project();
    let path = dir.path();
    ok(path, &["sprite", "new", "cat"]);
    ok(path, &["sprite", "new", "dog"]);
    fs::write(path.join("cat/script.spc"), "on started { send(\"Hit\", 5, \"a\"); send(\"go\", 1); }\n")
        .unwrap();
    let dog = "on received(\"hit\", num a, str b) { } on received(\"go\", num a) { }\n";
    fs::write(path.join("dog/script.spc"), dog).unwrap();
    ok(path, &["build"]);
    let json = read_sb3(path).0;
    let expected = serde_json::json!({
        "sent:0:hit": ["message hit 1", ""],
        "sent:1:hit": ["message hit 2", ""],
        "sent:0:go": ["message go", ""],
    });
    assert_eq!(json["targets"][0]["variables"], expected);
    assert_eq!(json["targets"][1]["variables"], serde_json::json!({}));
    // The menu under a name that is worked out shows a message of the project, even if there is no other.
    fs::write(path.join("cat/script.spc"), "let m = \"a\"; on started { send(m); }\n").unwrap();
    fs::write(path.join("dog/script.spc"), "").unwrap();
    ok(path, &["build"]);
    let json = read_sb3(path).0;
    assert_eq!(json["targets"][0]["broadcasts"], serde_json::json!({ "message:message1": "message1" }));
}

/// `cat.hp` reads a variable of the sprite `cat`.
#[test]
fn variables_of_other_sprites_have_to_exist() {
    let first = |stage: &str, cat: &str| problems(stage, cat, "").into_iter().next();
    let cat = "let hp = 5; num[] scores = [];";
    assert_eq!(first("on started { if (cat.hp > 1) { stop_all(); } }", cat), None);
    let error = |stage: &str, place: &str, message: &str| {
        let found = first(stage, cat).unwrap_or_default();
        assert!(found.starts_with(&format!("error: {place}: ")) && found.contains(message), "{found}");
    };
    error("on started { let a = cat.lives; }", "script.spc:1:26", "lives");
    error("on started { let a = cat.scores[0]; }", "script.spc:1:22", "`cat.scores` is a list");
    error("on started { cat.hp = 1; }", "script.spc:1:14", "cat");
    error("let a = cat.hp;", "script.spc:1:9", "before anything runs");
}

#[test]
fn values_of_clones_have_to_fit() {
    let first = |stage: &str, cat: &str| problems(stage, cat, "").into_iter().next();
    let taking = "on cloned(num id) { say(str(id)); }\n";
    assert_eq!(first("", &format!("{taking}on started {{ create_clone(5); }}")), None);
    assert_eq!(
        first("", &format!("{taking}on started {{ create_clone(); }}")).unwrap(),
        "error: cat/script.spc:2:14: `on cloned` takes `num`, but this gives it no values"
    );
    // The ones that come from outside of the sprite have none.
    for stage in [
        "on started { create_clone_of(\"cat\"); }",
        "fn copy() { create_clone(); }",
        "fn copy<T>(T a) { create_clone(); }",
    ] {
        let start = if stage.contains("<T>") { "on started { copy(1); }" } else { "on started { copy(); }" };
        let start = if stage.starts_with("fn") { start } else { "" };
        let found = first(stage, &format!("{taking}{start}")).unwrap_or_default();
        assert!(found.starts_with("error: ") && found.contains("without values"), "{stage}: {found}");
    }
}

/// A function for every type is checked once for each type, and for each sprite if it is the stage's.
#[test]
fn problems_in_functions_for_every_type_are_reported_once() {
    let note = "fn note<T>(T a) { send(\"nobody\"); switch_backdrop(\"missing\"); }\n";
    let calls = "on started { note(1); note(\"a\"); }";
    let expected = |file: &str| {
        vec![
            format!("warning: {file}:1:24: \"nobody\" is sent, but no `on received(...)` waits for it"),
            format!("warning: {file}:1:51: there is no backdrop \"missing\"; costumes has \"backdrop1\""),
        ]
    };
    assert_eq!(problems(&format!("{note}{calls}"), "", ""), expected("script.spc"));
    assert_eq!(problems("", &format!("{note}{calls}"), ""), expected("cat/script.spc"));
    assert_eq!(problems(note, calls, ""), expected("script.spc"));
    assert_eq!(problems(note, "", "").len(), 1);

    // What is wrong for one type is shown where a sprite uses it.
    let found =
        problems("fn double<T>(T a) -> num { return a * 2; }", "on started { let a = double(\"x\"); }", "");
    assert!(found[0].starts_with("error: cat/script.spc:1:22: `double` in the stage's script"), "{found:?}");

    let send = "// The same file for all of them.\nfn hit<T>(T a) { send(\"hit\", a); }";
    let found = problems(send, "on started { hit(1); }", "on received(\"hit\", str by) { say(by); }");
    assert!(found[0].contains("script.spc:2:23: this sends") && !found[0].contains("cat"), "{found:?}");
    let copy = "// The same file for all of them.\nfn copy<T>(T a) { create_clone_of(\"dog\"); }";
    let found = problems(copy, "on started { copy(1); }", "on cloned(num id) { say(str(id)); }");
    assert!(found[0].starts_with("error: script.spc:2:35: this creates a clone"), "{found:?}");
}

/// Adds these files to a new project, and returns what `spc` says about it.
fn output_with(files: &[(&str, &str)]) -> String {
    let dir = project();
    let path = dir.path();
    for (name, text) in files {
        if let Some((sprite, "script.spc")) = name.split_once('/') {
            ok(path, &["sprite", "new", sprite]);
        }
        fs::create_dir_all(path.join(name).parent().unwrap()).unwrap();
        fs::write(path.join(name), text).unwrap();
    }
    String::from_utf8(spc(path, &[]).stderr).unwrap()
}

#[test]
fn scripts_can_import_files() {
    // In a circle, by several files, and with constants that need the ones of another file.
    let math =
        "import \"deep/more.spc\";\nconst TWICE = TOP * 2;\nfn twice(num a) -> num { return more(a) * 2; }";
    let more =
        "import \"../math.spc\";\nconst TOP = 5;\nfn more(num a) -> num { return a + TOP; }\nenum K { A, B }";
    let files = [
        ("script.spc", "import \"lib/math.spc\";\nnum r = TWICE;\non started { r = twice(TOP); }"),
        ("lib/math.spc", math),
        ("lib/deep/more.spc", more),
        // Both the stage and this sprite import it.
        ("cat/script.spc", "import \"../lib/deep/more.spc\";\nimport \"own.spc\";\non started { go(K.B); }"),
        ("cat/own.spc", "fn go(K k) { move_steps(more(1)); say(\"${k}\"); }"),
        ("dog/script.spc", "import \"../cat/own.spc\";\non started { go(K.A); r = twice(2); }"),
    ];
    assert_eq!(output_with(&files), "");
}

#[test]
fn problems_in_imported_files_are_reported_there() {
    let place = |files: &[(&str, &str)]| output_with(files).lines().next().unwrap_or_default().to_owned();
    let script =
        ("script.spc", "// A script that is longer than the file.\nimport \"a.spc\";\non started { f(); }");
    let cases = [
        ("// é\nfn f() { x = 1; }", "error: a.spc:2:10: variable `x` does not exist"),
        ("fn f() { @ }", "error: a.spc:1:10: unknown character `@`"),
        ("fn f() { say(\"a ${1 + } b\"); }", "error: a.spc:1:23: expected a value, found `}`"),
        ("fn f() {", "error: a.spc:1:8: this `{` is never closed"),
        ("on started { }", "error: a.spc:1:4: a file that is imported cannot have `on` blocks"),
        ("go();", "error: a.spc:1:1: this has to go inside a function, which the script can call"),
        ("num b = f();", "error: a.spc:1:9: function `f()` does not exist"),
        (
            "fn f() { send(\"m\"); }",
            "warning: a.spc:1:15: \"m\" is sent, but no `on received(...)` waits for it",
        ),
        ("import \"b/c.spc\";", "error: a.spc:1:8: `b/c.spc` does not exist"),
        ("import \"script.spc\";", "error: a.spc:1:8: a script cannot be imported by itself"),
    ];
    for (file, message) in cases {
        let found = place(&[script, ("a.spc", file)]);
        assert!(found.starts_with(message), "{file}: {found}");
    }
    // A sprite can call the stage's functions, which can be in another file.
    let stage = ("script.spc", "import \"a.spc\";");
    let sprite = ("cat/script.spc", "on started { f(); }");
    let found = place(&[stage, ("a.spc", "// é\nfn f() { play_sound(\"no\"); }"), sprite]);
    assert!(found.starts_with("warning: a.spc:2:21: there is no sound \"no\"; cat/sounds has"), "{found}");
}

#[test]
fn imported_files_can_have_private_parts() {
    let first = |files: &[(&str, &str)]| output_with(files).lines().next().unwrap_or_default().to_owned();
    fn script(code: &str) -> (&str, &str) {
        ("script.spc", code)
    }
    let elsewhere = |place: &str, name: &str| {
        format!("error: {place}: `{name}` is `private`, so only the file that declares it can use it")
    };
    let file = "private num n = 1;\nprivate const C = 2;\nprivate struct S { num x; }\nprivate enum E { a }\n\
                private fn f() { n++; }\nprivate fn g<T>(T x) { }\nfn go() { f(); g(S(C)); g(E.a); }";
    for (code, name, column) in [
        ("n = 2;", "n", 14),
        ("let x = C;", "C", 22),
        ("let x = S(1);", "S", 22),
        ("let x = E.a;", "E", 22),
        ("f();", "f", 14),
        ("g(1);", "g", 14),
    ] {
        let source = format!("import \"a.spc\";\non started {{ {code} }}");
        let place = format!("script.spc:2:{column}");
        assert_eq!(first(&[script(&source), ("a.spc", file)]), elsewhere(&place, name));
        // The same if the stage imports the file, and a sprite uses it.
        let source = format!("on started {{ {code} }}");
        let files = [script("import \"a.spc\";"), ("a.spc", file), ("cat/script.spc", source.as_str())];
        assert_eq!(first(&files), elsewhere(&format!("cat/script.spc:1:{column}"), name));
    }
    // Others can have the same names, and the functions for everyone still work.
    let own = "num n = 1;\nconst C = \"c\";\nstruct S { str y; str z; }\nenum E { b }\nfn f() { n = 5; }\n\
               fn g(num a) { n = a; }\n\
               on started { go(); f(); g(1); let s = S(C, z: \"\"); let e = E.b; if (s.y == C && e == E.b) { n = 2; } }";
    let with_import = format!("import \"a.spc\";\n{own}");
    assert_eq!(output_with(&[script(&with_import), ("a.spc", file)]), "");
    assert_eq!(output_with(&[script("import \"a.spc\";"), ("a.spc", file), ("cat/script.spc", own)]), "");
    // Other scripts cannot read private variables of a sprite.
    let cat = ("cat/script.spc", "private num hp = 1;");
    assert_eq!(first(&[script("on started { let x = cat.hp; }"), cat]), elsewhere("script.spc:1:26", "hp"));
}

/// Without `private`, two files cannot use the same name.
#[test]
fn names_in_imported_files_are_only_there_once() {
    let hint =
        "in another file; write `private` in front of one of them, so that only its own file can use it";
    for (code, message) in [
        ("num x = 1;", "1:5: variable `x` already exists"),
        ("const x = 1;", "1:7: constant"),
        ("fn x() { }", "1:4: function `x()` already exists"),
        ("fn x<T>(T a) { }", "1:4: there is a function `x` for every type with as many parameters already"),
        ("struct x { num a; }", "1:8: struct `x` already exists"),
        ("enum x { a }", "1:6: enum `x` already exists"),
    ] {
        let message = message.replace("constant", "variable `x` already exists");
        let files =
            [("script.spc", "import \"a.spc\";\nimport \"b.spc\";"), ("a.spc", code), ("b.spc", code)];
        let output = output_with(&files);
        assert!(output.starts_with(&format!("error: b.spc:{message} {hint}\n")), "{output}");
        let private = format!("private {code}");
        // It does not matter which one it is, or if both are.
        for (a, b) in [(code, private.as_str()), (&private, code), (&private, &private)] {
            let output = output_with(&[files[0], ("a.spc", a), ("b.spc", b)]);
            assert!(!output.contains("error"), "{output}");
        }
    }
}

#[test]
fn paths_of_imported_files_are_checked() {
    let error = |files: &[(&str, &str)]| {
        let output = output_with(files);
        output.lines().next().unwrap().strip_prefix("error: ").unwrap().to_owned()
    };
    let lib = ("lib.spc", "");
    let cat = |script| ("cat/script.spc", script);
    assert_eq!(
        error(&[lib, cat("import \"lib.spc\";")]),
        "cat/script.spc:1:8: `cat/lib.spc` does not exist; to import `lib.spc`, write `import \"../lib.spc\";`"
    );
    assert_eq!(
        error(&[lib, ("script.spc", "import \"lib\";")]),
        "script.spc:1:8: `lib` does not exist; to import `lib.spc`, write `import \"lib.spc\";`"
    );
    assert_eq!(
        error(&[cat(""), ("script.spc", "import \"cat\";")]),
        "script.spc:1:8: `cat` is a folder, and not a file"
    );
    assert_eq!(
        error(&[cat("import \"../script.spc\";")]),
        "cat/script.spc:1:8: sprites can use what the stage's script declares without importing it"
    );
    assert!(error(&[("script.spc", "import \"a\\\\b.spc\";")]).contains("write `/` between folders"));
    for path in ["", "/a.spc"] {
        let script = format!("import \"{path}\";");
        assert!(error(&[("script.spc", &script)]).contains("the path of a file from the folder of this one"));
    }
}

/// A file for several scripts has more than each of them needs.
#[test]
fn unused_parts_of_imported_files_are_fine() {
    let file = "struct S { num x; }\nfn a() { send(\"m\"); switch_backdrop(\"no\"); }\nfn b() { }";
    let script = ("script.spc", "import \"a.spc\";\non started { b(); }");
    assert_eq!(output_with(&[script, ("a.spc", file)]), "");
    // Two sprites that import the same file only need one warning.
    let script = "import \"../a.spc\";\non started { a(); }";
    let output = output_with(&[("cat/script.spc", script), ("dog/script.spc", script), ("a.spc", file)]);
    assert_eq!(output.matches("warning:").count(), 2, "{output}");
}

#[test]
fn switches_without_a_case_for_every_value_are_reported() {
    let stage = |cases: &str| {
        format!(
            "enum K {{ A, B, C }}\nfn f(K k) {{ switch (k) {{ case K.A {{ }} {cases} }} }}\non started {{ f(K.A); }}"
        )
    };
    let warning = "warning: script.spc:2:21: this `switch` has no `case` for ";
    let hint = "; add what is missing, or `else { }` if nothing should happen then";
    // Sprites check the function again.
    let sprite = "on started { f(K.B); }";
    assert_eq!(problems(&stage(""), sprite, sprite), [format!("{warning}`K.B` and `K.C`{hint}")]);
    assert_eq!(problems(&stage("case K.C { }"), sprite, ""), [format!("{warning}`K.B`{hint}")]);
    assert!(problems(&stage("case K.B, K.C { }"), sprite, "").is_empty());
    assert!(problems(&stage("else { }"), sprite, "").is_empty());
}

#[test]
fn items_that_a_list_never_has_are_reported() {
    let places = |stage: &str, cat: &str| -> Vec<String> {
        let found = problems(stage, cat, "");
        found.iter().map(|line| line.split(": ").nth(1).unwrap().to_owned()).collect()
    };
    let start = |body: &str| format!("on started {{ {body} }}");
    assert_eq!(
        problems(&start("let a = [1, 2]; let b = a[9];"), "", ""),
        [
            "warning: script.spc:1:40: `a` never has more than 2 items, and the first one is `a[0]`, so there is no `a[9]`"
        ]
    );
    assert_eq!(
        problems(&start("num[] a = []; let b = a[0];"), "", ""),
        ["warning: script.spc:1:38: `a` never has any items, so there is no `a[0]`"]
    );
    // Also what changes or removes one, and lists in lists.
    assert_eq!(places(&start("let a = [1, 2]; a[2] = 1; remove(a, 3); a[1] += 1; a[2] += 1;"), "").len(), 3);
    assert_eq!(places(&start("let a = [[1], [2]]; let b = a[2][0] + a[1][0];"), "").len(), 1);
    // One that something adds to, or that becomes a longer one.
    for body in [
        "let a = [1]; add(a, 2); let b = a[1];",
        "let a = [1]; insert(a, 0, 2); let b = a[1];",
        "let a = [1]; let c = [1, 2]; let b = a[1]; a = c;",
        "let a = [1]; more(a); let b = a[1];",
        "let a = made(); let b = a[1];",
        "let a = split(\"a b\", \" \"); let b = a[1];",
    ] {
        let functions =
            "fn more(num[] a) { add(a, 1); } fn made() -> num[] { num[] a = []; more(a); return a; }";
        let used = "on clicked { let a = made(); more(a); }";
        assert!(places(&format!("{functions} {used} {}", start(body)), "").is_empty(), "{body}");
    }
    // Every script can add to the lists of the stage.
    let stage = "let a = [1];\non started { let b = a[1]; }";
    assert_eq!(places(stage, "on started { let c = a[3]; }"), ["script.spc:2:24", "cat/script.spc:1:24"]);
    assert!(places(stage, "on started { add(a, 1); }").is_empty());
}

fn output(out: &Output) -> (String, String) {
    (String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
}

#[test]
fn check_finds_the_same_problems_and_writes_nothing() {
    let dir = project();
    let path = dir.path();
    fs::write(path.join("script.spc"), "fn f() { }\non started { say(1); }").unwrap();
    let (built, checked) = (spc(path, &["build"]), spc(path, &["check"]));
    assert!(!built.status.success() && !checked.status.success());
    assert_eq!(output(&built).1, output(&checked).1);

    fs::write(path.join("script.spc"), "fn f() { }\non started { sleep(1); }").unwrap();
    let checked = spc(path, &["check"]);
    assert!(checked.status.success());
    let (stdout, stderr) = output(&checked);
    assert_eq!(stdout, "Found no errors\n");
    assert!(stderr.contains("no `on` block uses `f`"), "{stderr}");
    assert!(!path.join("project.sb3").exists());

    // Pictures and sounds are part of the project too.
    fs::remove_file(path.join("costumes/backdrop1.svg")).unwrap();
    fails(path, &["check"], "has no SVG, PNG or JPG picture");
    let empty = TempDir::new().unwrap();
    for command in ["check", "watch", "format"] {
        fails(empty.path(), &[command], "not in a project directory");
    }
}

#[test]
fn format_changes_all_scripts_of_the_project() {
    let outer = TempDir::new().unwrap();
    ok(outer.path(), &["new", "p"]);
    let path = &outer.path().join("p");
    ok(path, &["sprite", "new", "cat"]);
    assert_eq!(output(&spc(path, &["format"])).0, "All scripts are tidy\n");

    let write = |name: &str, text: &str| fs::write(path.join(name), text).unwrap();
    let read = |name: &str| fs::read_to_string(path.join(name)).unwrap();
    write("script.spc", "import \"../outside.spc\";\nimport \"missing.spc\";\nlet a=1;\n");
    write("cat/script.spc", "import \"../shared.spc\";\n");
    write("shared.spc", "let b=1; // b\n");
    write("other.spc", "let c=1;\n");
    write("../outside.spc", "let d=1;\n");
    fails(path, &["format", "--check"], "not tidy: script.spc, shared.spc; run \"spc format\"");
    assert_eq!(read("shared.spc"), "let b=1; // b\n");
    assert_eq!(output(&spc(path, &["format"])).0, "Formatted script.spc\nFormatted shared.spc\n");
    assert_eq!(read("shared.spc"), "let b = 1; // b\n");
    assert!(read("script.spc").ends_with("let a = 1;\n"));
    assert_eq!((read("other.spc"), read("../outside.spc")), ("let c=1;\n".into(), "let d=1;\n".into()));
    ok(path, &["format", "--check"]);

    // One mistake, and nothing changes.
    write("script.spc", "let a=1;\n");
    write("shared.spc", "let b=;\n");
    fails(path, &["format"], "shared.spc:1:7: expected a value");
    assert_eq!(read("script.spc"), "let a=1;\n");
    fs::write(path.join("shared.spc"), b"let b=1; // caf\xe9\n").unwrap();
    fails(path, &["format"], "cannot format shared.spc: save the file as UTF-8 first");
    assert_eq!(fs::read(path.join("shared.spc")).unwrap(), b"let b=1; // caf\xe9\n");
}

/// Stops the program when a test is over, also if it fails.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn watch_compiles_after_each_change() {
    let dir = project();
    let path = dir.path();
    let mut command = Command::new(env!("CARGO_BIN_EXE_spc"));
    command.arg("watch").current_dir(path).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut running = Running(command.spawn().unwrap());
    let (sender, lines) = mpsc::channel();
    let pipes: [Box<dyn Read + Send>; 2] =
        [Box::new(running.0.stdout.take().unwrap()), Box::new(running.0.stderr.take().unwrap())];
    for pipe in pipes {
        let sender = sender.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(pipe).lines().map_while(Result::ok) {
                let _ = sender.send(line);
            }
        });
    }
    let wait_for = |text: &str| loop {
        let line = lines.recv_timeout(Duration::from_secs(30)).unwrap_or_else(|e| panic!("{text}: {e}"));
        if line.contains(text) {
            break;
        }
    };
    wait_for("Wrote project.sb3");

    fs::write(path.join("script.spc"), "import \"a.spc\"; on started { f(); }").unwrap();
    wait_for("Changed: script.spc");
    wait_for("`a.spc` does not exist");
    // Also files that were not there before, and new versions of them.
    fs::write(path.join("a.spc"), "fn f() { sleep(1); }").unwrap();
    wait_for("Changed: a.spc");
    wait_for("Wrote project.sb3");
    fs::write(path.join("a.spc"), "fn f() { sleep(23); }").unwrap();
    wait_for("Wrote project.sb3");
    assert!(read_sb3(path).0.to_string().contains("\"23\""));

    ok(path, &["sprite", "new", "cat"]);
    wait_for("Changed: config.json");
    wait_for("Wrote project.sb3");
    fs::copy(path.join("costumes/backdrop1.svg"), path.join("cat/costumes/b.svg")).unwrap();
    wait_for("Changed: cat/costumes/b.svg");
    wait_for("Wrote project.sb3");
    assert!(running.0.try_wait().unwrap().is_none());
}
