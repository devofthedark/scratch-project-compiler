//! Formats every script of the tests, the README and the library.

use std::fs;
use std::path::{Path, PathBuf};

use spc::format::format;
use spc::syntax::parser::parse;

fn scripts(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            scripts(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "spc") {
            found.push(path);
        }
    }
}

/// `spc::format` checks itself that the tokens and comments stay the same.
#[test]
fn formatting_works_for_every_script() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut paths = Vec::new();
    for folder in ["src", "tests/fixtures", "tests/vm/programs"] {
        scripts(&root.join(folder), &mut paths);
    }
    let mut count = 0;
    for path in paths {
        let Ok(source) = fs::read_to_string(&path) else { continue };
        spc::with_large_stack(|| {
            if parse(&source).is_err() {
                return;
            }
            let name = path.display();
            let once = format(&source).unwrap_or_else(|e| panic!("{name}: {}", e.message));
            assert_eq!(format(&once).unwrap(), once, "{name}: the second time");
            count += 1;
        });
    }
    assert!(count > 500, "{count}");
}

#[test]
fn the_readme_and_the_library_are_tidy() {
    let mut library = Vec::new();
    scripts(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut library);
    assert!(library.len() >= 3);
    for path in library {
        let source = fs::read_to_string(&path).unwrap();
        assert_eq!(format(&source).unwrap(), source, "{}", path.display());
    }
    let readme = include_str!("../README.md");
    for program in readme.split("```").skip(1).step_by(2).filter(|block| block.contains(';')) {
        let program = program.trim_start_matches("spc").trim_start();
        assert_eq!(format(program).unwrap(), program);
    }
}
