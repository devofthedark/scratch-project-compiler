//! The Scratch Project Compiler: turns `.spc` source into Scratch 3 projects.

pub mod cli;
pub mod codegen;
pub mod diagnostics;
pub mod lower;
pub mod project;
pub mod sb3;
pub mod sema;
pub mod syntax;

/// Compiles the script of one target. `name` is the sprite's name, or `.` for the stage.
///
/// Also returns the variables that the script shares with other targets if it is the stage's.
pub fn compile_script(
    source: &str,
    name: &str,
    stage: &lower::Stage,
) -> diagnostics::Result<(lower::Program, std::collections::BTreeSet<String>)> {
    let items = syntax::parser::parse(source)?;
    let script = sema::check(&items, &stage.shared)?;
    Ok((lower::lower(&script, name, stage), script.top_level_names()))
}
