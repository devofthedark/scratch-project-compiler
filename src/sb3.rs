//! Builds `project.sb3` from a project folder.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};

use md5::{Digest, Md5};
use serde_json::{Map, Value as Json, json};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::blocks;
use crate::codegen::{self, AssetNames, BlockIds, DEFAULT_MESSAGE, Start, message_id};
use crate::diagnostics::{Diagnostic, Span};
use crate::imports::{self, Files, Loaded};
use crate::lengths::{self, ItemUse};
use crate::letters;
use crate::lost::{LostChange, Original, Returned};
use crate::lower::{self, Block, Debugging, Literal, Program, ShownAs, Stage, VarRef};
use crate::picture::{Picture, prepare_svg};
use crate::project::config::{self, CostumeConfig, ProjectConfig, SpriteConfig};
use crate::project::scaffold::{BLANK_COSTUME, write_atomic};
use crate::project::{
    CONFIG_FILE, COSTUMES_DIR, OUTPUT_FILE, SCRIPT_FILE, SOUNDS_DIR, is_own_folder, is_reserved_name,
    require_project,
};
use crate::sema::{
    Display, DisplayStyle, MessageUse, MessageValue, NameKind, NameUse, STARTED_MESSAGE, Shared, Sprites,
    Type, Warning,
};

/// The pictures that Scratch can show.
const PICTURE_FORMATS: [&str; 4] = ["svg", "png", "jpg", "jpeg"];

/// Other common pictures, which people may expect to work.
const OTHER_PICTURE_FORMATS: [&str; 9] = ["avif", "bmp", "gif", "heic", "heif", "psd", "tif", "tiff", "webp"];

/// The sound files that Scratch can play.
const SOUND_FORMATS: [&str; 2] = ["wav", "mp3"];

/// Other common sound files, which people may expect to work.
const OTHER_SOUND_FORMATS: [&str; 9] = ["aac", "aif", "aiff", "caf", "flac", "m4a", "ogg", "opus", "wma"];

const ROTATION_STYLES: [&str; 3] = ["all around", "left-right", "don't rotate"];

/// Compiles the project in `dir`. The output file is only touched once everything has succeeded. With `has_checks`, the
/// project looks for mistakes while it runs.
pub fn build(dir: &Path, has_checks: bool) -> Result<(), String> {
    run(dir, true, has_checks)
}

/// Finds the same problems as `build`, but writes nothing.
pub fn check(dir: &Path) -> Result<(), String> {
    run(dir, false, false)
}

fn run(dir: &Path, writes: bool, has_checks: bool) -> Result<(), String> {
    require_project(dir)?;
    let project: ProjectConfig = config::read(&dir.join(CONFIG_FILE))?;

    let mut seen = BTreeSet::new();
    let mut sprites = Vec::new();
    for name in &project.sprites {
        if is_reserved_name(name) {
            eprintln!("warning: skipping sprite \"{name}\": Scratch reserves that name");
            continue;
        }
        if !is_own_folder(name) {
            return Err(format!("{CONFIG_FILE} lists \"{name}\", which is not a sprite folder"));
        }
        if !seen.insert(name) {
            return Err(format!("{CONFIG_FILE} lists sprite \"{name}\" more than once"));
        }
        let folder = dir.join(name);
        let sprite: SpriteConfig = config::read(&folder.join(CONFIG_FILE))?;
        sprites.push((folder, name, sprite));
    }
    let names: Vec<&str> = sprites.iter().map(|(_, name, _)| name.as_str()).collect();
    let mut scripts = compile_all(dir, &names, has_checks)?;
    let output = lower::output();
    let has_output = scripts.iter().any(|script| script.program.has_output);
    if has_output {
        scripts[0].program.reset.push(Block::Clear(output.clone()));
    }

    check_messages(&scripts)?;
    let mut displays = check_displays(&scripts)?;
    displays.insert(&output.id, lower::output_display());
    check_clones(&scripts, &names)?;

    let programs: Vec<&Program> = scripts.iter().map(|script| &script.program).collect();
    let mut builder = Builder {
        ids: BlockIds::default(),
        assets: Assets::default(),
        start: Start::choose(&programs),
        messages: messages(&programs),
        backdrops: Vec::new(),
    };
    let mut targets = vec![builder.stage(dir, &project, programs[0])?];
    for ((folder, name, sprite), program) in sprites.iter().zip(&programs[1..]) {
        targets.push(builder.sprite(folder, name, sprite, program)?);
    }
    builder.add_letters(&mut targets, &programs);
    if has_output {
        targets[0]["lists"][&output.id] = json!([output.name, []]);
    }
    for variable in programs.iter().flat_map(|program| &program.message_values) {
        targets[0]["variables"][&variable.id] = json!([variable.name, ""]);
    }

    let names = std::iter::once(None).chain(sprites.iter().map(|(_, name, _)| Some(name.as_str())));
    if writes {
        let programs = names.zip(programs.iter().copied());
        write_project(dir, &builder.assets, &targets, monitors(programs, &displays))?;
    }
    let mut reporter = Reporter::default();
    print_warnings(&scripts, &mut reporter);
    warn_about_items(&scripts, &mut reporter);
    warn_about_functions(&scripts, &mut reporter);
    warn_about_structs(&scripts, &mut reporter);
    warn_about_discarded_structs(&scripts, &mut reporter);
    warn_about_lost_changes(&scripts, &mut reporter);
    warn_about_messages(&scripts, &mut reporter);
    suggest_no_refresh(&scripts, &mut reporter);
    for (index, script) in scripts.iter().enumerate() {
        // Without the sprite for comparing letters.
        warn_about_names(&scripts, script, &targets[..scripts.len()], index, &mut reporter);
    }
    Ok(())
}

fn write_project(dir: &Path, assets: &Assets, targets: &[Json], monitors: Vec<Json>) -> Result<(), String> {
    let json = json!({
        "targets": targets,
        "monitors": monitors,
        "extensions": extensions(targets),
        "meta": {
            "semver": "3.0.0",
            "vm": "12.0.2-hotfix",
            "agent": concat!("Scratch Project Compiler ", env!("CARGO_PKG_VERSION")),
        },
    });
    let archive = assets.archive(&json).map_err(|e| format!("cannot create {OUTPUT_FILE}: {e}"))?;
    write_atomic(&dir.join(OUTPUT_FILE), &archive)
}

/// What can be on the stage: the variables and lists that a script shows at some point. The blocks for that do nothing
/// in a project without these, unless someone has opened it in the editor. All of them start hidden, and Scratch finds a
/// free place for each one that has none in `displays` when it shows up. The programs come with the names of their sprites.
fn monitors<'a>(
    programs: impl Iterator<Item = (Option<&'a str>, &'a Program)>,
    displays: &BTreeMap<&str, Display>,
) -> Vec<Json> {
    let mut monitors = BTreeMap::new();
    for (sprite, program) in programs {
        for shown in &program.shown {
            let is_own = program.variables.contains(shown) || program.lists.contains(shown);
            let (opcode, mode, key, value) = match shown.is_list {
                true => ("data_listcontents", "list", "LIST", json!([])),
                false => ("data_variable", "default", "VARIABLE", json!("")),
            };
            let mut monitor = json!({
                "id": shown.id,
                "mode": mode,
                "opcode": opcode,
                "params": { key: shown.name },
                "spriteName": sprite.filter(|_| is_own),
                "value": value,
                "width": 0,
                "height": 0,
                "x": null,
                "y": null,
                "visible": false,
            });
            if !shown.is_list {
                monitor["sliderMin"] = json!(0);
                monitor["sliderMax"] = json!(100);
                monitor["isDiscrete"] = json!(true);
            }
            if let Some(Display { place, size, style }) = displays.get(shown.id.as_str()) {
                if let Some((x, y)) = place {
                    // Counted from the top left corner of the stage.
                    monitor["x"] = json_number(x + 240.0);
                    monitor["y"] = json_number(180.0 - y);
                }
                if let Some((width, height)) = size {
                    monitor["width"] = json_number(*width);
                    monitor["height"] = json_number(*height);
                }
                match style {
                    DisplayStyle::Normal => {}
                    DisplayStyle::Large => monitor["mode"] = json!("large"),
                    DisplayStyle::Slider { min, max, is_whole } => {
                        monitor["mode"] = json!("slider");
                        monitor["sliderMin"] = json_number(*min);
                        monitor["sliderMax"] = json_number(*max);
                        monitor["isDiscrete"] = json!(is_whole);
                    }
                }
            }
            // Several scripts can show the same variable of the stage.
            monitors.insert(shown.id.clone(), monitor);
        }
    }
    monitors.into_values().collect()
}

/// A script and what is needed to show problems in it.
struct Compiled {
    program: Program,
    files: Files,
}

/// Prints problems that do not stop the compiler, each one once. Several scripts can have the same function, from the
/// stage or from a file that they import.
#[derive(Default)]
struct Reporter {
    shown: BTreeSet<String>,
}

impl Reporter {
    fn warn(&mut self, files: &Files, span: Span, message: impl Into<String>) {
        self.print("warning", files, Diagnostic { span, message: message.into() });
    }

    fn hint(&mut self, files: &Files, span: Span, message: impl Into<String>) {
        self.print("hint", files, Diagnostic { span, message: message.into() });
    }

    fn print(&mut self, kind: &str, files: &Files, problem: Diagnostic) {
        let text = format!("{kind}: {}", files.render(&problem));
        if !self.shown.contains(&text) {
            eprintln!("{text}");
            self.shown.insert(text);
        }
    }
}

/// Every message of the project, by identifier. If spellings differ, Scratch shows the first one everywhere.
fn messages(programs: &[&Program]) -> BTreeMap<String, String> {
    let mut messages = BTreeMap::new();
    let used = programs.iter().flat_map(|program| program.sent.iter().chain(&program.received));
    for name in used.filter_map(MessageUse::text) {
        messages.entry(message_id(name)).or_insert_with(|| name.to_owned());
    }
    if messages.is_empty() && programs.iter().any(|program| !program.sent.is_empty()) {
        // The menu under a name that is worked out has to show something.
        messages.insert(message_id(DEFAULT_MESSAGE), DEFAULT_MESSAGE.into());
    }
    messages
}

/// Whether a message can have this name, which is written out.
fn fits(message: &MessageUse, name: &str) -> bool {
    fn rest_fits(parts: &[Option<String>], name: &str) -> bool {
        match parts {
            [] => name.is_empty(),
            [Some(text), rest @ ..] => {
                name.strip_prefix(&text.to_lowercase()).is_some_and(|name| rest_fits(rest, name))
            }
            // Two of these never follow each other, so the next part is one to look for.
            [None] => true,
            [None, rest @ ..] => name.char_indices().any(|(start, _)| rest_fits(rest, &name[start..])),
        }
    }
    rest_fits(&message.name, &name.to_lowercase())
}

/// Checks that every message brings the values that its `on received` blocks take.
fn check_messages(scripts: &[Compiled]) -> Result<(), String> {
    // The first `on received` that takes values, for each message.
    let mut expected: BTreeMap<String, (&Compiled, &MessageUse)> = BTreeMap::new();
    let types = |values: &[MessageValue]| match values {
        [] => "no values".to_owned(),
        values => values.iter().map(|value| format!("`{}`", value.ty)).collect::<Vec<_>>().join(" and "),
    };
    let every = |list: fn(&Program) -> &Vec<MessageUse>| {
        scripts
            .iter()
            .flat_map(move |script| list(&script.program).iter().map(move |message| (script, message)))
    };
    let taking = every(|program| &program.received).filter(|(_, message)| !message.values.is_empty());
    for (is_sent, (script, message)) in
        taking.map(|found| (false, found)).chain(every(|program| &program.sent).map(|found| (true, found)))
    {
        let Some(name) = message.text() else { continue };
        let (other, first) = match is_sent {
            false => *expected.entry(message_id(name)).or_insert((script, message)),
            true => match expected.get(&message_id(name)) {
                Some(first) => *first,
                None => continue,
            },
        };
        if first.values == message.values {
            continue;
        }
        let other = if first.from_stage { &scripts[0] } else { other };
        let place = other.files.line(first.span);
        let (found, wanted) = (types(&message.values), types(&first.values));
        let message_text = if found == wanted {
            format!("the structs that come with \"{name}\" have other fields than in {place}")
        } else if is_sent {
            format!("this sends \"{name}\" with {found}, but `on received` in {place} takes {wanted}")
        } else {
            format!("this takes {found} from \"{name}\", but `on received` in {place} takes {wanted}")
        };
        let error = Diagnostic { span: message.span, message: message_text };
        let file = if message.from_stage { &scripts[0] } else { script };
        return Err(file.files.render(&error));
    }
    Ok(())
}

/// How the variables and lists with these identifiers look on the stage. Fails if the scripts do not agree.
fn check_displays(scripts: &[Compiled]) -> Result<BTreeMap<&str, Display>, String> {
    let mut first: BTreeMap<&str, (&Files, &ShownAs)> = BTreeMap::new();
    for script in scripts {
        for shown in &script.program.displays {
            let files = if shown.from_stage { &scripts[0].files } else { &script.files };
            let (other, known) = first.entry(&shown.variable.id).or_insert((files, shown));
            if known.display != shown.display {
                let message = format!(
                    "`{}` looks different in {}, but a display always stays the same; write the settings only once",
                    shown.variable.name,
                    other.line(known.span)
                );
                return Err(files.render(&Diagnostic { span: shown.span, message }));
            }
        }
    }
    Ok(first.into_iter().map(|(id, (_, shown))| (id, shown.display)).collect())
}

/// Checks that nothing creates a clone without the values that its `on cloned` takes. `sprites` are the names that go with
/// the scripts after the one of the stage.
fn check_clones(scripts: &[Compiled], sprites: &[&str]) -> Result<(), String> {
    for script in scripts {
        for NameUse { name, span, from_stage, .. } in
            script.program.names.iter().filter(|name| name.is_cloned)
        {
            let sprite = sprites.iter().zip(&scripts[1..]).find(|(sprite, _)| *sprite == name);
            let Some((_, Compiled { program: Program { clone_values, .. }, .. })) = sprite else { continue };
            if clone_values.is_empty() {
                continue;
            }
            let types: Vec<String> = clone_values.iter().map(|ty| format!("`{ty}`")).collect();
            let message = format!(
                "this creates a clone of \"{name}\" without values, but its `on cloned` takes {}; send it a message, \
                 and let it use `create_clone(...)` itself",
                types.join(" and ")
            );
            let file = if *from_stage { &scripts[0] } else { script };
            return Err(file.files.render(&Diagnostic { span: *span, message }));
        }
    }
    Ok(())
}

/// What the compiler has found while it checked the scripts.
fn print_warnings(scripts: &[Compiled], reporter: &mut Reporter) {
    for script in scripts {
        for Warning { message, span, from_stage } in &script.program.warnings {
            let file = if *from_stage { &scripts[0] } else { script };
            reporter.warn(&file.files, *span, message);
        }
    }
}

/// Scratch does nothing if a list has no item with a number.
fn warn_about_items(scripts: &[Compiled], reporter: &mut Reporter) {
    let all: Vec<&lengths::Items> = scripts.iter().map(|script| &script.program.items).collect();
    for script in scripts {
        for item in &script.program.items.uses {
            let Some(most) = lengths::most(item, &all).filter(|most| item.index >= *most) else { continue };
            let ItemUse { list, index, span, from_stage, .. } = item;
            // One that is written out has no name.
            let is_named = !list.starts_with('[');
            let shown_list = if is_named { format!("`{list}`") } else { "this list".into() };
            let number = |index: usize| match is_named {
                true => format!("`{list}[{index}]`"),
                false => format!("item number {index}"),
            };
            let (first, missing) = (number(0), number(*index));
            let has = match most {
                0 => "any items".into(),
                1 => format!("more than one item, and that is {first}"),
                _ => format!("more than {most} items, and the first one is {first}"),
            };
            let message = format!("{shown_list} never has {has}, so there is no {missing}");
            let file = if *from_stage { &scripts[0] } else { script };
            reporter.warn(&file.files, *span, message);
        }
    }
}

/// A function that is missing in the editor is confusing, unless `spc` says so. Most likely, the call was forgotten.
fn warn_about_functions(scripts: &[Compiled], reporter: &mut Reporter) {
    for Compiled { program, files } in scripts {
        for (name, span) in &program.unused {
            // Not every script needs all of a file that several can import.
            if files.is_imported(*span) || program.is_stage && is_used_by_sprite(scripts, *span) {
                continue;
            }
            let message = format!("no `on` block uses `{name}`, so it is left out of the project");
            reporter.warn(files, *span, message);
        }
    }
}

/// Whether this function is from an imported file, and nothing uses it. What such a function does is not a problem for
/// this project.
fn is_spare(scripts: &[Compiled], script: &Compiled, function: Option<Span>) -> bool {
    function.is_some_and(|span| {
        script.files.is_imported(span)
            && script.program.unused.iter().any(|(_, other)| *other == span)
            && !(script.program.is_stage && is_used_by_sprite(scripts, span))
    })
}

/// Whether a sprite uses the function of the stage whose name is here.
fn is_used_by_sprite(scripts: &[Compiled], function: Span) -> bool {
    scripts.iter().any(|script| script.program.from_stage.contains(&function))
}

/// The same for structs. Sprites can use the ones of the stage.
fn warn_about_structs(scripts: &[Compiled], reporter: &mut Reporter) {
    for Compiled { program, files } in scripts {
        for (name, span) in &program.unused_structs {
            let is_used = |script: &Compiled| script.program.structs_from_stage.contains(name);
            if files.is_imported(*span) || program.is_stage && scripts.iter().any(is_used) {
                continue;
            }
            let message = format!("nothing uses the struct `{name}`");
            reporter.warn(files, *span, message);
        }
    }
}

/// Changing a struct in a function only changes the copy that it returns.
fn warn_about_discarded_structs(scripts: &[Compiled], reporter: &mut Reporter) {
    for Compiled { program, files } in scripts {
        for (name, span, has_lists) in &program.discarded {
            let what = if *has_lists { "value" } else { "struct" };
            let message = format!(
                "`{name}` only works out a {what}, which is not used here; store it in a variable, as in \
                 `p = {name}(...)`"
            );
            reporter.warn(files, *span, message);
        }
    }
}

/// Changing a copy of a struct does not change the original.
fn warn_about_lost_changes(scripts: &[Compiled], reporter: &mut Reporter) {
    for Compiled { program, files } in scripts {
        for LostChange { copy, original, span, read } in &program.lost {
            let changes_original =
                |name: &String| scripts.iter().any(|script| script.program.changes_of_shared.contains(name));
            if read.as_ref().is_some_and(changes_original) {
                continue;
            }
            let (original, hint) = match original {
                Original::Place(place) => {
                    (format!("of `{place}`"), format!("to keep the change, add `{place} = {copy};` after it"))
                }
                Original::Looped(list) => (
                    format!("of `{list}[...]`"),
                    format!("to change the item itself, write `for (ref {copy} in {list})`"),
                ),
                Original::Param(param) if param == copy => {
                    let message = format!(
                        "a function gets a copy of a struct, and nothing uses this change to `{copy}`; to keep the \
                         change, return `{copy}` from the function, or write `ref` in front of its type"
                    );
                    reporter.warn(files, *span, message);
                    continue;
                }
                Original::Param(param) => (
                    format!("of `{param}`"),
                    format!("to keep the change, return `{copy}` from the function"),
                ),
                Original::Function(name, Returned::Item) => (
                    format!("that `{name}` returned"),
                    format!("to change the item itself, let `{name}` return its number instead"),
                ),
                Original::Function(name, Returned::Variable) => (
                    format!("that `{name}` returned"),
                    format!("to keep the change, store `{copy}` again after it"),
                ),
            };
            let problem = match read {
                Some(_) => "so this change to it does not reach the original",
                None => "and nothing uses this change to it",
            };
            let message = format!("`{copy}` is a copy {original}, {problem}; {hint}");
            reporter.warn(files, *span, message);
        }
    }
}

/// Calculations wait for the screen, but only while another script moves something.
fn suggest_no_refresh(scripts: &[Compiled], reporter: &mut Reporter) {
    let timings = || scripts.iter().map(|script| &script.program.timing).enumerate();
    let mut suggested = BTreeSet::new();
    for (own, Compiled { program, .. }) in scripts.iter().enumerate() {
        for calculation in &program.timing.calculations {
            let is_slowed = |event: &usize| {
                timings().any(|(target, timing)| {
                    let is_other = |other: &usize| target != own || timing.has_clones || other != event;
                    timing.animations.iter().any(is_other)
                })
            };
            if !calculation.events.iter().any(is_slowed) {
                continue;
            }
            // Several sprites can use the same function of the stage, which comes first here.
            let file = if calculation.from_stage { 0 } else { own };
            if !suggested.insert((file, calculation.span.start)) {
                continue;
            }
            let message = format!(
                "`{}` only calculates, but waits for the screen in every round while something moves; write \
                 `[no_refresh]` before its `{{` to make it faster",
                calculation.name
            );
            reporter.hint(&scripts[file].files, calculation.span, message);
        }
    }
}

/// A message that is only sent or only received does nothing, which is most likely a spelling mistake.
fn warn_about_messages(scripts: &[Compiled], reporter: &mut Reporter) {
    let sent = || scripts.iter().flat_map(|script| &script.program.sent);
    let received = || scripts.iter().flat_map(|script| &script.program.received);
    for (own, script) in scripts.iter().enumerate() {
        let program = &script.program;
        let mut warnings = Vec::new();
        let is_used = |message: &&MessageUse| !is_spare(scripts, script, message.function);
        for message in program.sent.iter().filter(is_used) {
            let mut receivers =
                received().filter(|other| other.text().is_some_and(|name| fits(message, name))).peekable();
            let problem = match message.text() {
                Some(name) if receivers.peek().is_none() => {
                    format!("\"{name}\" is sent, but no `on received(...)` waits for it")
                }
                None if receivers.peek().is_none() => {
                    "no `on received(...)` waits for a message with a name like this".into()
                }
                // If one of them takes values, they are the right ones.
                Some(name)
                    if !message.values.is_empty() && receivers.all(|other| other.values.is_empty()) =>
                {
                    format!(
                        "nothing uses the values that come with \"{name}\"; to get them, write \
                         `on received(\"{name}\", {} value)`",
                        message.values[0].ty
                    )
                }
                _ => continue,
            };
            let file = if message.from_stage { 0 } else { own };
            warnings.push((file, Diagnostic { span: message.span, message: problem }));
        }
        for message in &program.received {
            if let Some(name) = message.text()
                && !sent().any(|other| fits(other, name))
            {
                let problem = format!("\"{name}\" is never sent");
                warnings.push((own, Diagnostic { span: message.span, message: problem }));
            }
        }
        warnings.sort_by_key(|(file, warning)| (*file, warning.span.start));
        for (file, warning) in warnings {
            reporter.warn(&scripts[file].files, warning.span, warning.message);
        }
    }
}

/// Scratch does nothing if a sprite, costume, backdrop or sound does not exist. `own` is the position of the script's
/// target.
fn warn_about_names(
    scripts: &[Compiled],
    script: &Compiled,
    targets: &[Json],
    own: usize,
    reporter: &mut Reporter,
) {
    let names = |list: &[Json]| -> Vec<String> {
        list.iter().filter_map(|entry| entry["name"].as_str()).map(str::to_owned).collect()
    };
    let assets =
        |target: usize, kind: &str| names(targets[target][kind].as_array().map_or(&[], Vec::as_slice));
    let folder = |name: &str| Path::new(script.files.script()).with_file_name(name).display().to_string();
    for NameUse { kind, name, span, function, from_stage, .. } in &script.program.names {
        let is_left_out = |span: &Span| script.program.unused.iter().any(|(_, other)| other == span);
        if is_spare(scripts, script, *function) {
            continue;
        }
        // The stage has no costumes of its own, so this is in a function for sprites, which are the ones to check.
        if own == 0 && *kind == NameKind::Costume {
            continue;
        }
        // Only the sprites that use this function need the sound.
        if own == 0
            && *kind == NameKind::Sound
            && function.is_some_and(|span| is_left_out(&span) && is_used_by_sprite(scripts, span))
        {
            continue;
        }
        let (what, place, known) = match kind {
            NameKind::Sprite => ("sprite", "the project".into(), names(&targets[1..])),
            NameKind::Costume => ("costume", folder(COSTUMES_DIR), assets(own, "costumes")),
            NameKind::Backdrop | NameKind::BackdropEvent => {
                ("backdrop", COSTUMES_DIR.into(), assets(0, "costumes"))
            }
            NameKind::Sound => ("sound", folder(SOUNDS_DIR), assets(own, "sounds")),
        };
        // Scratch also takes the number of a costume or sound as text.
        let is_number = !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_digit());
        let exists = match kind {
            NameKind::Sprite => known.contains(name),
            NameKind::BackdropEvent => known.iter().any(|other| other.to_uppercase() == name.to_uppercase()),
            NameKind::Costume | NameKind::Backdrop | NameKind::Sound => known.contains(name) || is_number,
        };
        if exists {
            continue;
        }
        let known: Vec<String> = known.iter().map(|name| format!("\"{name}\"")).collect();
        let known = match (known.is_empty(), kind) {
            (false, _) => known.join(", "),
            (true, NameKind::Sound) => "no WAV or MP3 files".into(),
            (true, _) => format!("no {what}s"),
        };
        let message = format!("there is no {what} \"{name}\"; {place} has {known}");
        let file = if *from_stage { &scripts[0] } else { script };
        reporter.warn(&file.files, *span, message);
    }
}

/// Compiles the script of the stage, and the ones of the sprites with these names, in this order.
fn compile_all(dir: &Path, sprites: &[&str], has_checks: bool) -> Result<Vec<Compiled>, String> {
    let stage_script = imports::load(dir, SCRIPT_FILE, None)?;
    // The errors of the stage come first.
    let load = |name: &&str| imports::load(dir, &format!("{name}/{SCRIPT_FILE}"), Some(&stage_script));
    let sprite_scripts: Vec<Result<Loaded, String>> = sprites.iter().map(load).collect();
    let mut known = known_sprites(&stage_script, sprites, &sprite_scripts);
    loop {
        let compile = |script: &Loaded, name: &str, stage: Option<&Stage>| {
            let stage_files = stage.map(|_| &stage_script.files);
            let debugging = Debugging { files: &script.files, stage_files, has_checks };
            crate::compile_items(&script.items, name, stage, &known, &debugging)
                .map_err(|e| script.files.render(&e))
        };
        let (program, shared) = compile(&stage_script, ".", None)?;
        let taken = program.variables.iter().chain(&program.lists).map(|variable| variable.name.clone());
        let stage = Stage { shared, taken: taken.collect() };
        let mut scripts = vec![Compiled { program, files: stage_script.files.clone() }];
        let mut renamed = BTreeMap::new();
        for (name, script) in sprites.iter().zip(&sprite_scripts) {
            let script = script.as_ref().map_err(String::clone)?;
            let (program, _) = compile(script, name, Some(&stage))?;
            if !program.renamed.is_empty() {
                renamed.insert((*name).to_owned(), program.renamed.clone());
            }
            scripts.push(Compiled { program, files: script.files.clone() });
        }
        // What the others read does not change these names, so the second time is right.
        if !known.has_sprites() || known.renamed == renamed {
            return Ok(scripts);
        }
        known.renamed = renamed;
    }
}

/// The variables of the sprites with these names that some script could read.
fn known_sprites(stage: &Loaded, names: &[&str], scripts: &[Result<Loaded, String>]) -> Sprites {
    let mut known = Sprites::default();
    // Working these out takes time, and most projects do not need them.
    let is_named = |name: &str| {
        std::iter::once(stage).chain(scripts.iter().flatten()).flat_map(|script| script.files.sources()).any(
            |source| {
                source
                    .match_indices(name)
                    .any(|(start, _)| source[start + name.len()..].trim_start().starts_with('.'))
            },
        )
    };
    let mut shared = None;
    for (name, script) in names.iter().zip(scripts).filter(|(name, _)| is_named(name)) {
        let shared = shared.get_or_insert_with(|| crate::declarations(&stage.items, None));
        // If the stage has an error in its declarations, that is the one to show.
        match (shared, script) {
            (Ok(shared), Ok(script)) => {
                known.add(name, crate::declarations(&script.items, Some(shared)).ok().as_ref(), shared);
            }
            (Ok(shared), Err(_)) => known.add(name, None, shared),
            (Err(_), _) => known.add(name, None, &Shared::default()),
        }
    }
    known
}

struct Builder {
    ids: BlockIds,
    assets: Assets,
    start: Start,
    messages: BTreeMap<String, String>,
    /// The names of the stage's costumes, once the stage is done.
    backdrops: Vec<String>,
}

impl Builder {
    fn stage(&mut self, dir: &Path, project: &ProjectConfig, program: &Program) -> Result<Json, String> {
        let mut target =
            self.target(dir, "the stage", program, &project.costumes, &project.default_costume)?;
        target.extend(object(json!({
            "name": "Stage",
            "isStage": true,
            "volume": 100,
            "layerOrder": 0,
        })));
        // Messages belong to the whole project, but Scratch keeps them here.
        let mut messages = self.messages.clone();
        if self.start == Start::Message {
            messages.insert(message_id(STARTED_MESSAGE), STARTED_MESSAGE.into());
        }
        target.insert("broadcasts".into(), json!(messages));
        Ok(target.into())
    }

    fn sprite(
        &mut self,
        dir: &Path,
        name: &str,
        sprite: &SpriteConfig,
        program: &Program,
    ) -> Result<Json, String> {
        // Scratch refuses to load a project with these, without saying why.
        if !ROTATION_STYLES.contains(&sprite.rotation_style.as_str()) {
            return Err(format!(
                "sprite \"{name}\": rotation_style must be one of \"{}\"",
                ROTATION_STYLES.join("\", \"")
            ));
        }
        if sprite.layer < 1 {
            return Err(format!("sprite \"{name}\": layer must be at least 1"));
        }
        let owner = format!("sprite \"{name}\"");
        let mut target = self.target(dir, &owner, program, &sprite.costumes, &sprite.default_costume)?;
        target.extend(object(json!({
            "name": name,
            "isStage": false,
            "volume": sprite.volume,
            "layerOrder": sprite.layer,
            "visible": sprite.visible,
            "x": sprite.starting_x,
            "y": sprite.starting_y,
            "size": sprite.size,
            "direction": sprite.starting_rotation,
            "draggable": sprite.draggable,
            "rotationStyle": sprite.rotation_style,
        })));
        Ok(target.into())
    }

    /// Adds the lists of the stage that scripts need to compare texts or change their case, and the hidden sprite for
    /// comparing them. See `letters`.
    fn add_letters(&mut self, targets: &mut Vec<Json>, programs: &[&Program]) {
        let is_used = |list: &VarRef| programs.iter().any(|program| program.letter_lists.contains(list));
        for (list, items) in letters::lists().with_items() {
            if is_used(&list) {
                targets[0]["lists"][list.id] = json!([list.name, items]);
            }
        }
        // Only putting a letter into the name of the sprite takes this one.
        if !is_used(&letters::lists().before) {
            return;
        }
        // It goes behind the others, so that they can still go in front of each other as before.
        for sprite in &mut targets[1..] {
            sprite["layerOrder"] = json!(sprite["layerOrder"].as_i64().unwrap_or(1).saturating_add(1));
        }
        let id = self.assets.add(BLANK_COSTUME.into(), "svg");
        targets.push(json!({
            "name": letters::sprite_name(),
            "isStage": false,
            "variables": {},
            "lists": {},
            "broadcasts": {},
            "blocks": {},
            "comments": {},
            "currentCostume": 0,
            "costumes": [{
                "assetId": id,
                "name": "letters",
                "md5ext": format!("{id}.svg"),
                "dataFormat": "svg",
                "rotationCenterX": 0,
                "rotationCenterY": 0,
            }],
            "sounds": [],
            "volume": 100,
            "layerOrder": 1,
            "visible": false,
            "x": 0,
            "y": 0,
            "size": 100,
            "direction": 90,
            "draggable": false,
            "rotationStyle": "all around",
        }));
    }

    /// The parts that the stage and sprites have in common.
    fn target(
        &mut self,
        dir: &Path,
        owner: &str,
        program: &Program,
        configured: &BTreeMap<String, CostumeConfig>,
        default_costume: &str,
    ) -> Result<Map<String, Json>, String> {
        let costumes = find_costumes(&dir.join(COSTUMES_DIR), configured)?;
        let folder = dir.join(COSTUMES_DIR);
        let Some(current) = costumes.iter().position(|costume| costume.is_called(default_costume, &folder))
        else {
            let problem = if default_costume.is_empty() {
                "default_costume is not set".into()
            } else {
                format!("default_costume is \"{default_costume}\", but there is no such costume")
            };
            let names: Vec<_> = costumes.iter().map(|costume| format!("\"{}\"", costume.name)).collect();
            return Err(match names.is_empty() {
                true => format!("{owner}: {problem}; add an SVG, PNG or JPG picture to {}", folder.display()),
                false => format!("{owner}: {problem}; choose one of: {}", names.join(", ")),
            });
        };
        let mut entries = Vec::new();
        for Costume { name, path, config } in &costumes {
            let data = fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
            // New projects have a pivot of 0 for their first costume, so that counts as not set.
            let pivot = Some((config.pivot_x, config.pivot_y)).filter(|pivot| *pivot != (0.0, 0.0));
            if extension(path).as_deref() == Some("svg") {
                let (data, center) = prepare_svg(data);
                let (x, y) = pivot.or(center).unwrap_or_default();
                let id = self.assets.add(data, "svg");
                entries.push(json!({
                    "assetId": id,
                    "name": name,
                    "md5ext": format!("{id}.svg"),
                    "dataFormat": "svg",
                    "rotationCenterX": x,
                    "rotationCenterY": y,
                }));
                continue;
            }
            let picture = Picture::read(data).map_err(|problem| {
                format!("{} {problem}; open it in a picture editor and save it as PNG", path.display())
            })?;
            let (x, y) = match pivot {
                Some((x, y)) => (x * picture.scale, y * picture.scale),
                None => (f64::from(picture.width) / 2.0, f64::from(picture.height) / 2.0),
            };
            let id = self.assets.add(picture.data, picture.extension);
            entries.push(json!({
                "assetId": id,
                "name": name,
                "md5ext": format!("{id}.{}", picture.extension),
                "dataFormat": picture.extension,
                "bitmapResolution": picture.resolution,
                "rotationCenterX": x,
                "rotationCenterY": y,
            }));
        }
        let mut sounds = Vec::new();
        for File { name, extension, path } in find_sounds(&dir.join(SOUNDS_DIR))? {
            let data = fs::read(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
            if !is_sound(&data, &extension) {
                eprintln!(
                    "warning: {} is not a real {} file, so Scratch may not play it; convert it with a sound editor",
                    path.display(),
                    extension.to_uppercase()
                );
            }
            // Scratch measures the length itself when it loads the project.
            let id = self.assets.add(data, &extension);
            sounds.push(json!({
                "assetId": id,
                "name": name,
                "md5ext": format!("{id}.{extension}"),
                "dataFormat": extension,
                "format": "",
            }));
        }
        let names = |entries: &[Json]| -> Vec<String> {
            entries.iter().filter_map(|entry| entry["name"].as_str()).map(str::to_owned).collect()
        };
        if program.is_stage {
            self.backdrops = names(&entries);
        }
        let names = AssetNames {
            costumes: names(&entries),
            backdrops: self.backdrops.clone(),
            sounds: names(&sounds),
            messages: self.messages.values().cloned().collect(),
        };
        let initial = |variable: &VarRef| match (program.initial.get(&variable.id), variable.ty) {
            (Some(literal), _) => literal_json(literal),
            (None, _) if variable.is_list => json!([]),
            (None, Type::Num) => json!(0),
            (None, Type::Str) => json!(""),
            (None, Type::Bool) => json!(false),
        };
        let entry = |variable: &VarRef| match variable.is_cloud() {
            true => json!([variable.name, initial(variable), true]),
            false => json!([variable.name, initial(variable)]),
        };
        let variables: Map<String, Json> =
            program.variables.iter().map(|v| (v.id.clone(), entry(v))).collect();
        let lists: Map<String, Json> =
            program.lists.iter().map(|list| (list.id.clone(), json!([list.name, initial(list)]))).collect();
        Ok(object(json!({
            "variables": variables,
            "lists": lists,
            "broadcasts": {},
            "blocks": codegen::generate(program, self.start, &names, &mut self.ids),
            "comments": {},
            "currentCostume": current,
            "costumes": entries,
            "sounds": sounds,
        })))
    }
}

struct Costume {
    name: String,
    path: PathBuf,
    config: CostumeConfig,
}

impl Costume {
    /// Lets the file system decide whether two spellings are the same file. Some ignore case, for example.
    fn is_called(&self, name: &str, dir: &Path) -> bool {
        let is_same_file = || {
            let extension = self.path.extension().unwrap_or_default().display();
            let named = fs::canonicalize(dir.join(format!("{name}.{extension}")));
            named.is_ok_and(|named| fs::canonicalize(&self.path).is_ok_and(|own| own == named))
        };
        self.name == name || is_same_file()
    }
}

/// Configured costumes first, then any other picture in the folder. Both are in alphabetical order.
fn find_costumes(dir: &Path, configured: &BTreeMap<String, CostumeConfig>) -> Result<Vec<Costume>, String> {
    for File { path, .. } in find_files(dir, &OTHER_PICTURE_FORMATS)? {
        eprintln!(
            "warning: {} is left out, because costumes are SVG, PNG or JPG files; save it as PNG with a picture editor",
            path.display()
        );
    }
    let mut others: Vec<Costume> = different_names(find_files(dir, &PICTURE_FORMATS)?)?
        .into_iter()
        .map(|File { name, path, .. }| Costume { name, path, config: CostumeConfig::default() })
        .collect();

    let mut costumes = Vec::new();
    for (name, config) in configured {
        let exact = others.iter().position(|costume| costume.name == *name);
        let Some(index) = exact.or_else(|| others.iter().position(|costume| costume.is_called(name, dir)))
        else {
            return Err(format!(
                "{CONFIG_FILE} lists costume \"{name}\", but {} has no SVG, PNG or JPG picture with that name",
                dir.display()
            ));
        };
        costumes.push(Costume { name: name.clone(), config: config.clone(), ..others.remove(index) });
    }
    costumes.append(&mut others);
    Ok(costumes)
}

/// The sounds in a folder, in alphabetical order.
fn find_sounds(dir: &Path) -> Result<Vec<File>, String> {
    // Git does not keep empty folders, so it may be missing.
    if !dir.exists() {
        return Ok(Vec::new());
    }
    for File { path, .. } in find_files(dir, &OTHER_SOUND_FORMATS)? {
        eprintln!(
            "warning: {} is left out, because Scratch only plays WAV and MP3 files; convert it with a sound editor",
            path.display()
        );
    }
    different_names(find_files(dir, &SOUND_FORMATS)?)
}

/// Fails if two files only differ in their extension, because scripts leave that out.
fn different_names(files: Vec<File>) -> Result<Vec<File>, String> {
    match files.windows(2).find(|pair| pair[0].name == pair[1].name) {
        Some([one, other]) => Err(format!(
            "{} and {} would both be called \"{}\"; rename one of them",
            one.path.display(),
            other.path.display(),
            one.name
        )),
        _ => Ok(files),
    }
}

/// Whether a file starts like one of this format. Scratch replaces a sound that it cannot read with silence.
fn is_sound(data: &[u8], extension: &str) -> bool {
    if extension == "wav" {
        return data.starts_with(b"RIFF") && data.get(8..12) == Some(b"WAVE");
    }
    // Some programs put zeros before the sound. It starts with information about it, or with eleven bits that are
    // set and then the version and layer. `01` is layer 3.
    let start = data.iter().position(|byte| *byte != 0).unwrap_or(0);
    let data = &data[start..];
    data.starts_with(b"ID3") || matches!(data, [0xff, second, ..] if second & 0b1110_0110 == 0b1110_0010)
}

/// In lower case.
fn extension(path: &Path) -> Option<String> {
    path.extension().and_then(|extension| extension.to_str()).map(str::to_ascii_lowercase)
}

struct File {
    /// Without the extension.
    name: String,
    /// In lower case.
    extension: String,
    path: PathBuf,
}

/// The extensions that the blocks of a project belong to.
fn extensions(targets: &[Json]) -> BTreeSet<&str> {
    let blocks = targets.iter().filter_map(|target| target["blocks"].as_object()).flat_map(Map::values);
    blocks.filter_map(|block| block["opcode"].as_str()).filter_map(blocks::extension).collect()
}

/// The files in a folder with one of these extensions, in alphabetical order.
fn find_files(dir: &Path, extensions: &[&str]) -> Result<Vec<File>, String> {
    let problem = |e: std::io::Error| format!("cannot read {}: {e}", dir.display());
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).map_err(problem)? {
        let path = entry.map_err(problem)?.path();
        let Some(extension) = extension(&path).filter(|extension| extensions.contains(&extension.as_str()))
        else {
            continue;
        };
        // Macs put these next to the real files on some disks.
        let is_mac_data = path.file_name().is_some_and(|name| name.as_encoded_bytes().starts_with(b"._"));
        if is_mac_data || !path.is_file() {
            continue;
        }
        let name = path.file_stem().and_then(|name| name.to_str());
        let name = name.ok_or_else(|| format!("{} is not valid UTF-8", path.display()))?.to_owned();
        files.push(File { name, extension, path });
    }
    files.sort_by(|a, b| (&a.name, &a.path).cmp(&(&b.name, &b.path)));
    Ok(files)
}

fn literal_json(literal: &Literal) -> Json {
    match literal {
        Literal::Number(number) => json_number(*number),
        Literal::Text(text) => json!(text),
        Literal::Bool(value) => json!(value),
        Literal::List(items) => items.iter().map(literal_json).collect(),
    }
}

/// Whole numbers are written without a decimal point, as Scratch does.
fn json_number(number: f64) -> Json {
    let whole = number as i64;
    let is_whole = whole as f64 == number && whole.unsigned_abs() < 1 << 53;
    if is_whole { json!(whole) } else { json!(number) }
}

fn object(json: Json) -> Map<String, Json> {
    match json {
        Json::Object(map) => map,
        other => unreachable!("{other} is not an object"),
    }
}

/// Files that go into the archive, named by their contents so that equal ones are stored once.
#[derive(Default)]
struct Assets(BTreeMap<String, Vec<u8>>);

impl Assets {
    fn add(&mut self, data: Vec<u8>, extension: &str) -> String {
        let id: String = Md5::digest(&data).iter().map(|byte| format!("{byte:02x}")).collect();
        self.0.insert(format!("{id}.{extension}"), data);
        id
    }

    fn archive(&self, project: &Json) -> zip::result::ZipResult<Vec<u8>> {
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .compression_level(Some(9));
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        zip.start_file("project.json", options)?;
        zip.write_all(&config::pretty(project))?;
        for (name, data) in &self.0 {
            zip.start_file(name.as_str(), options)?;
            zip.write_all(data)?;
        }
        Ok(zip.finish()?.into_inner())
    }
}
