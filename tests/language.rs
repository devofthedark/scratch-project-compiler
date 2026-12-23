//! Runs every program in `tests/fixtures`.

mod common;

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use serde_json::{Map, Value};
use spc::codegen::{self, BlockIds};
use spc::lower::Stage;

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

/// Compiles a stage script, and checks that it only uses variables it creates.
fn compile(source: &str) -> Result<Map<String, Value>, String> {
    spc::with_large_stack(|| compile_here(source))
}

fn compile_here(source: &str) -> Result<Map<String, Value>, String> {
    let (program, _) = spc::compile_script(source, ".", &Stage::default()).map_err(|e| {
        let (line, column) = e.position(source);
        format!("{line}:{column}: {}", e.message)
    })?;
    let blocks = codegen::generate(&program, &mut BlockIds::default());
    let mut used = BTreeSet::new();
    common::references(&Value::Object(blocks.clone()), &mut used);
    let created: BTreeSet<_> =
        program.variables.iter().chain(&program.stack).map(|v| (v.id.clone(), v.name.clone())).collect();
    assert!(used.is_subset(&created), "undeclared: {:?}", used.difference(&created));
    Ok(blocks)
}

#[test]
fn invalid_programs_are_rejected_at_the_right_place() {
    let mut failures = Vec::new();
    for (name, source, expected) in fixtures("errors", "error") {
        match compile(&source) {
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
fn valid_programs_produce_the_expected_blocks() {
    let mut failures = Vec::new();
    for (name, source, expected) in
        ["baseline", "fixed", "types", "control"].into_iter().flat_map(|folder| fixtures(folder, "blocks"))
    {
        let blocks = compile(&source).unwrap_or_else(|e| panic!("{name}: {e}"));
        let found = common::dump(&blocks);
        if found != expected {
            failures.push(format!("{name}\n--- expected\n{expected}--- found\n{found}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_readme_compiles() {
    let readme = include_str!("../README.md");
    let programs: Vec<&str> = readme.split("```").skip(1).step_by(2).filter(|b| b.contains("fn ")).collect();
    assert!(programs.len() >= 2);
    for program in programs {
        let blocks = compile(program.trim_start_matches("spc")).unwrap_or_else(|e| panic!("{e}"));
        common::dump(&blocks);
    }
}
