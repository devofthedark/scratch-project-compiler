//! Runs every program in `tests/fixtures`.

mod common;

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use serde_json::{Map, Value};
use spc::codegen::{self, AssetNames, BlockIds, Start};
use spc::diagnostics::Diagnostic;
use spc::imports::Files;
use spc::lower::{self, Debugging, Stage};
use spc::sema::Sprites;
use spc::syntax::ast::Item;
use spc::syntax::parser::{parse, parse_from};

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

/// Compiles a script, and checks that it only uses variables it creates. A script that starts with `// stage` is the
/// stage's. Others are treated as a sprite's, which can use every block.
fn compile(source: &str) -> Result<Map<String, Value>, String> {
    compile_with(source, &AssetNames::default())
}

/// Compiles a script for a project with these costumes, backdrops and sounds.
fn compile_with(source: &str, names: &AssetNames) -> Result<Map<String, Value>, String> {
    spc::with_large_stack(|| compile_here(source, names))
}

fn compile_here(source: &str, names: &AssetNames) -> Result<Map<String, Value>, String> {
    let is_stage = source.starts_with("// stage");
    let files = Files::single("script.spc", source);
    parse(source).and_then(|items| compile_items(&items, is_stage, names, &files)).map_err(|e| {
        let (line, column) = e.position(source);
        format!("{line}:{column}: {}", e.message)
    })
}

fn compile_items(
    items: &[Item],
    is_stage: bool,
    names: &AssetNames,
    files: &Files,
) -> Result<Map<String, Value>, Diagnostic> {
    let nothing = Stage::default();
    let debugging = Debugging { files, stage_files: None, has_checks: false };
    let stage = (!is_stage).then_some(&nothing);
    let (program, _) = spc::compile_items(items, ".", stage, &Sprites::default(), &debugging)?;
    let blocks = codegen::generate(&program, Start::choose(&[&program]), names, &mut BlockIds::default());
    let mut used = BTreeSet::new();
    common::references(&Value::Object(blocks.clone()), &mut used);
    let output = lower::output();
    let created = program
        .variables
        .iter()
        .chain(&program.lists)
        .chain(&program.letter_lists)
        .chain(&program.message_values)
        .chain(program.has_output.then_some(&output));
    let created: BTreeSet<_> = created.map(|v| (v.id.clone(), v.name.clone())).collect();
    assert!(used.is_subset(&created), "undeclared: {:?}", used.difference(&created));
    Ok(blocks)
}

/// The editor takes a number in a menu for a name, both when it shows the menu and when it copies the block.
#[test]
fn numbers_that_are_also_names_stay_out_of_menus() {
    let names = |list: &[&str]| list.iter().map(|name| name.to_string()).collect();
    let names = AssetNames {
        costumes: names(&["costume1", "1", "2"]),
        backdrops: names(&["backdrop1", "3"]),
        sounds: names(&["4", "05"]),
        ..AssetNames::default()
    };
    for (call, input) in [
        ("switch_costume(2)", "COSTUME=(operator_add NUM1=0 NUM2=2)"),
        ("switch_costume(1 + 1)", "COSTUME=(operator_add NUM1=0 NUM2=2)"),
        ("switch_costume(3)", "COSTUME=(looks_costume COSTUME=3)"),
        ("switch_costume(\"2\")", "COSTUME=(looks_costume COSTUME=\"2\")"),
        ("switch_costume(str(1 + 1))", "COSTUME=(looks_costume COSTUME=\"2\")"),
        ("switch_costume(str(n))", "COSTUME=(operator_join STRING1=\"\" STRING2=$n)"),
        ("switch_costume(\"\" + str(n))", "COSTUME=(operator_join STRING1=\"\" STRING2=$n)"),
        ("switch_costume(n)", "COSTUME=(operator_add NUM1=0 NUM2=$n)"),
        ("switch_backdrop(3)", "BACKDROP=(operator_add NUM1=0 NUM2=3)"),
        ("switch_backdrop(2)", "BACKDROP=(looks_backdrops BACKDROP=2)"),
        ("play_sound(4)", "SOUND_MENU=(operator_add NUM1=0 NUM2=4)"),
        ("play_sound(5)", "SOUND_MENU=(sound_sounds_menu SOUND_MENU=5)"),
    ] {
        let blocks =
            common::dump(&compile_with(&format!("on started {{ let n = 1; {call}; }}"), &names).unwrap());
        assert!(blocks.contains(input), "{call}: {blocks}");
    }
    // Without such a name, both ways pick the same.
    let blocks = common::dump(&compile("on started { let n = 1; switch_costume(str(n)); }").unwrap());
    assert!(blocks.contains("COSTUME=$n"), "{blocks}");
}

/// The editor refuses a sprite variable with the name of one of the stage's.
#[test]
fn compiler_variables_of_sprites_and_the_stage_have_different_names() {
    let source = |n| {
        format!(
            "let {n} = 0; fn next() -> num {{ {n}++; return {n}; }} on started {{ let sum = next() + next(); }}"
        )
    };
    let names = |program: &spc::lower::Program| -> BTreeSet<String> {
        program.variables.iter().map(|variable| variable.name.clone()).collect()
    };
    let (stage, shared) = spc::compile_script(&source("a"), ".", None, &Sprites::default()).unwrap();
    let taken = names(&stage);
    assert!(taken.contains("return value") && taken.contains("temp 1"), "{taken:?}");
    let (sprite, _) = spc::compile_script(
        &source("b"),
        "cat",
        Some(&Stage { shared, taken: taken.clone() }),
        &Sprites::default(),
    )
    .unwrap();
    let own = names(&sprite);
    assert!(own.contains("cat.return value") && own.contains("cat.temp 1"), "{own:?}");
    assert!(own.is_disjoint(&taken), "{own:?} {taken:?}");
}

/// Structs of the stage are there in every sprite.
#[test]
fn sprites_share_the_structs_of_the_stage() {
    let source = "struct Point { num x; num y; } struct Marker { Point at; } \
                  Point place = Point(1, 2); Point[] path = [Point(3, 4)]; Marker other = Marker(place);";
    // The last value is not written out.
    assert!(spc::compile_script(source, ".", None, &Sprites::default()).is_err());
    let source = source.replace("Marker(place)", "Marker(Point(5, 6))");
    let compile = |sprite: &str| {
        let (_, shared) = spc::compile_script(&source, ".", None, &Sprites::default()).unwrap();
        let stage = Stage { shared, taken: BTreeSet::new() };
        spc::compile_script(sprite, "cat", Some(&stage), &Sprites::default())
            .map(|(program, _)| program)
            .map_err(|e| e.message)
    };
    let program = compile(
        "struct Line { Point from; Point to; } on started { \
         let line = Line(place, path[0]); place = line.to; other.at.x = sqrt(9); add(path, line.from); }",
    )
    .unwrap();
    let blocks = codegen::generate(
        &program,
        Start::choose(&[&program]),
        &AssetNames::default(),
        &mut BlockIds::default(),
    );
    let mut used = BTreeSet::new();
    common::references(&Value::Object(blocks), &mut used);
    for name in ["place.x", "place.y", "path.x", "path.y", "other.at.x"] {
        assert!(used.contains(&(format!(".:{name}"), name.into())), "{name}: {used:?}");
    }
    let own: Vec<&str> = program.variables.iter().map(|variable| variable.name.as_str()).collect();
    assert_eq!(own, ["line.from.x", "line.from.y", "line.to.x", "line.to.y"]);

    for sprite in ["struct Point { num z; }", "fn Point() { }"] {
        let error = compile(sprite).unwrap_err();
        assert!(error.contains("`Point`") && error.contains("shares it with every sprite"), "{error}");
    }
}

/// Each jump puts the rest of its loop inside another `if`.
#[test]
fn many_jumps_in_one_loop_compile() {
    let jumps = "if (a == 1) { if (a == 2) { continue; } if (a == 3) { break; } a++; } ".repeat(480);
    let result = compile(&format!("on started {{ let a = 0; while (a < 5) {{ {jumps} a++; }} }}"));
    assert!(result.is_ok(), "{result:?}");
}

/// Functions that are copied to where they are called must not make a short script grow without end, or become an error.
#[test]
fn copied_functions_stay_small() {
    let doubling = (1..60).map(|n| format!("fn f{n}(num x) -> num {{ return f{0}(f{0}(x)); }}\n", n - 1));
    let source = "fn f0(num x) -> num { return x + 1; }\n".to_owned() + &doubling.collect::<String>();
    let blocks = compile(&(source + "on started { let a = f59(1); }")).unwrap();
    assert!(blocks.len() < 1000, "{} blocks", blocks.len());

    let pow4 = "fn sq(num x) -> num { return x * x; } fn pow4(num x) -> num { return sq(sq(x)); }";
    let nested = format!("{}2{}", "pow4(".repeat(450), ")".repeat(450));
    let blocks = compile(&format!("{pow4} on started {{ let a = {nested}; }}")).unwrap();
    assert!(blocks.len() < 5000, "{} blocks", blocks.len());

    for count in [500, 1500, 2500] {
        let long = " + pow4(3)".repeat(count);
        let result = compile(&format!("{pow4} on started {{ say(1{long}); }}"));
        assert!(result.is_ok(), "{result:?}");
    }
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
        ["baseline", "fixed", "types", "control", "library", "events", "lists", "structs"]
            .into_iter()
            .flat_map(|folder| fixtures(folder, "blocks"))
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
    let programs: Vec<&str> = readme.split("```").skip(1).step_by(2).filter(|b| b.contains(';')).collect();
    assert!(programs.len() >= 3);
    for program in &programs {
        let is_stage = program.trim_start_matches("spc").trim_start().starts_with("// stage");
        // An imported file is the block that starts with its name.
        let mut items = Vec::new();
        let mut start = program.len() + 1;
        for item in parse(program.trim_start_matches("spc")).unwrap() {
            let Item::Import(path) = item else {
                items.push(item);
                continue;
            };
            let first = format!("\n// {}\n", path.text.strip_prefix("../").unwrap());
            let file =
                programs.iter().find(|program| program.starts_with(&first)).expect("it is in the README");
            items.extend(parse_from(file, start).unwrap());
            start += file.len() + 1;
        }
        // Imported files are not in here, but they have no `assert`.
        let files = Files::single("script.spc", program);
        let blocks = spc::with_large_stack(|| {
            compile_items(&items, is_stage, &AssetNames::default(), &files).map_err(|e| e.message)
        });
        common::dump(&blocks.unwrap_or_else(|e| panic!("{program}: {e}")));
    }
}

/// The name and parameter types of every library function, as in `say(str)`.
fn library_signatures() -> Vec<String> {
    let headers = spc::LIBRARY.lines().filter_map(|line| line.strip_prefix("fn "));
    let signatures = headers.map(|header| {
        let (name, rest) = header.split_once('(').unwrap();
        let params = rest.split_once(')').unwrap().0.split(", ").filter(|param| !param.is_empty());
        let types: Vec<&str> = params.map(|param| param.split_once(' ').unwrap().0).collect();
        format!("{name}({})", types.join(", "))
    });
    signatures.collect()
}

#[test]
fn the_readme_lists_the_library() {
    let readme = include_str!("../README.md");
    let missing: Vec<String> =
        library_signatures().into_iter().filter(|f| !readme.contains(&format!("`{f}"))).collect();
    assert!(missing.is_empty(), "not in the README: {missing:?}");
}

/// A function that a script declares itself hides the one of the library, so that older scripts keep working.
#[test]
fn scripts_can_replace_library_functions() {
    for function in spc::LIBRARY.split("\nfn ").skip(1) {
        let source = format!("fn {function}");
        compile(&source).unwrap_or_else(|e| panic!("{source}: {e}"));
    }
    // This one is not in the library, but works the same way.
    let source = "fn wait_until(num a, num b) -> num { return a; } on started { let c = wait_until(1, 2); }";
    compile(source).unwrap();
}
