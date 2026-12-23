//! Runs every program in `tests/fixtures`.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use spc::{sema, syntax::parser};

/// The `.spc` files of a fixture folder, with the text of the matching `.{expected}` file.
fn fixtures(folder: &str, expected: &str) -> Vec<(String, String, String)> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(folder);
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "spc") {
            let name = format!("{folder}/{}", path.file_stem().unwrap().to_string_lossy());
            let source = fs::read_to_string(&path).unwrap();
            found.push((name, source, fs::read_to_string(path.with_extension(expected)).unwrap()));
        }
    }
    found.sort();
    assert!(!found.is_empty());
    found
}

fn check(source: &str) -> Result<sema::Script, String> {
    parser::parse(source).and_then(|items| sema::check(&items, &BTreeSet::new())).map_err(|e| {
        let (line, column) = e.position(source);
        format!("{line}:{column}: {}", e.message)
    })
}

#[test]
fn invalid_programs_are_rejected_at_the_right_place() {
    let mut failures = Vec::new();
    for (name, source, expected) in fixtures("errors", "error") {
        match check(&source) {
            Ok(_) => failures.push(format!("{name}: accepted")),
            Err(error) if !error.starts_with(expected.trim_end()) => {
                failures.push(format!("{name}:\n  expected {expected}  found    {error}"));
            }
            Err(_) => {}
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn valid_programs_are_accepted() {
    for (name, source, _) in fixtures("baseline", "blocks").into_iter().chain(fixtures("fixed", "blocks")) {
        check(&source).unwrap_or_else(|e| panic!("{name}: {e}"));
    }
}

#[test]
fn the_readme_compiles() {
    let readme = include_str!("../README.md");
    let programs: Vec<&str> = readme.split("```").skip(1).step_by(2).filter(|b| b.contains("fn ")).collect();
    assert!(programs.len() >= 2);
    for program in programs {
        check(program.trim_start_matches("spc")).unwrap_or_else(|e| panic!("{e}"));
    }
}
