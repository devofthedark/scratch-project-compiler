//! The Scratch Project Compiler: turns `.spc` source into Scratch 3 projects.

pub mod blocks;
pub mod cli;
pub mod codegen;
pub mod diagnostics;
mod fold;
pub mod format;
pub mod hints;
pub mod imports;
mod instances;
pub mod lengths;
pub mod letters;
pub mod lost;
pub mod lower;
mod optimize;
mod order;
mod picture;
pub mod project;
pub mod sb3;
pub mod sema;
pub mod syntax;
mod watch;

use syntax::ast::Item;

/// Functions that every script can use.
pub const LIBRARY: &str = include_str!("library.spc");

/// Compiles the script of one target. `name` is the sprite's name, or `.` for the stage. `stage` is what a sprite
/// needs to know about the stage, and nothing for the stage itself. `sprites` has the variables of all sprites.
///
/// Mistakes that the project finds while it runs are in `script.spc`, or in the one of the sprite.
///
/// Also returns what the script shares with other targets if it is the stage's.
pub fn compile_script(
    source: &str,
    name: &str,
    stage: Option<&lower::Stage>,
    sprites: &sema::Sprites,
) -> diagnostics::Result<(lower::Program, sema::Shared)> {
    let path = |name: &str| match name {
        "." => project::SCRIPT_FILE.to_owned(),
        _ => format!("{name}/{}", project::SCRIPT_FILE),
    };
    let debugging = lower::Debugging {
        files: &imports::Files::single(&path(name), source),
        stage_files: None,
        has_checks: false,
    };
    compile_items(&syntax::parser::parse(source)?, name, stage, sprites, &debugging)
}

/// The same for a script that was read before, with what it imports.
pub fn compile_items(
    items: &[Item],
    name: &str,
    stage: Option<&lower::Stage>,
    sprites: &sema::Sprites,
    debugging: &lower::Debugging,
) -> diagnostics::Result<(lower::Program, sema::Shared)> {
    let library = syntax::parser::parse(LIBRARY).expect("the library is valid");
    let script =
        sema::check(items, &library, stage.map(|stage| &stage.shared), sprites, debugging.has_checks)?;
    let nothing = lower::Stage::default();
    Ok((lower::lower(&script, name, stage.unwrap_or(&nothing), debugging)?, script.shared))
}

/// What the script of a target declares outside every function and `on` block. Finds the errors in that, but in nothing
/// else.
pub fn declarations(items: &[Item], stage: Option<&sema::Shared>) -> diagnostics::Result<sema::Shared> {
    let declares = |item: &&Item| matches!(item, Item::Struct(_) | Item::Enum(_) | Item::Statement(..));
    let items: Vec<Item> = items.iter().filter(declares).cloned().collect();
    let library = syntax::parser::parse(LIBRARY).expect("the library is valid");
    Ok(sema::check(&items, &library, stage, &sema::Sprites::default(), false)?.shared)
}

/// Runs `work` with enough stack for the deepest program the parser accepts.
pub fn with_large_stack<T: Send>(work: impl FnOnce() -> T + Send) -> T {
    const STACK: usize = 256 << 20;
    std::thread::scope(|scope| {
        let thread = std::thread::Builder::new().stack_size(STACK).spawn_scoped(scope, work);
        match thread.expect("the system can start a thread").join() {
            Ok(result) => result,
            Err(panic) => std::panic::resume_unwind(panic),
        }
    })
}
