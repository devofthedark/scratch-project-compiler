//! The Scratch Project Compiler: turns `.spc` source into Scratch 3 projects.

pub mod blocks;
pub mod cli;
pub mod codegen;
pub mod diagnostics;
mod fold;
pub mod hints;
pub mod lower;
mod optimize;
mod picture;
pub mod project;
pub mod sb3;
pub mod sema;
pub mod syntax;

/// Functions that every script can use.
pub const LIBRARY: &str = include_str!("library.spc");

/// Compiles the script of one target. `name` is the sprite's name, or `.` for the stage. `stage` is what a sprite
/// needs to know about the stage, and nothing for the stage itself.
///
/// Also returns the variables that the script shares with other targets if it is the stage's.
pub fn compile_script(
    source: &str,
    name: &str,
    stage: Option<&lower::Stage>,
) -> diagnostics::Result<(lower::Program, std::collections::BTreeMap<String, sema::Shared>)> {
    let items = syntax::parser::parse(source)?;
    let library = syntax::parser::parse(LIBRARY).expect("the library is valid");
    let script = sema::check(&items, &library, stage.map(|stage| &stage.shared))?;
    let nothing = lower::Stage::default();
    Ok((lower::lower(&script, name, stage.unwrap_or(&nothing))?, script.top_level_variables()))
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
