//! Makes lowered blocks cheaper to run without changing what they do.

use std::collections::BTreeSet;

use crate::blocks;
use crate::lower::{
    Block, EventScript, HookBlock, HookInput, Live, Procedure, Value, VarRef, collect_reads, needed_before,
    needed_before_all,
};

/// Lets blocks read the result of a call where the call left it, instead of from a copy in a temporary variable.
///
/// Every call in the target leaves its result in the same variables, `results`. Those are only safe to read until
/// something else can run, so this only changes the block right after the call, and only if it reads its values once.
pub fn read_results_directly(blocks: &mut Vec<Block>, results: &[VarRef], temporaries: &BTreeSet<VarRef>) {
    Results { results, temporaries }.shorten(blocks, Live::new());
}

struct Results<'a> {
    results: &'a [VarRef],
    temporaries: &'a BTreeSet<VarRef>,
}

impl Results<'_> {
    /// `live` is what is still needed after `blocks`. Returns what is needed before them.
    fn shorten(&self, blocks: &mut Vec<Block>, mut live: Live) -> Live {
        // What is still needed once the block that was added last has read its values. Nothing if it could read them
        // again later.
        let mut after_reading: Option<Live> = None;
        for mut block in std::mem::take(blocks).into_iter().rev() {
            // Built back to front, and reversed at the end.
            if let Some((copy, result)) = self.copy(&block) {
                if !live.contains(copy) {
                    continue;
                }
                if let (Some(after), Some(next)) = (&after_reading, blocks.last_mut())
                    && !after.contains(copy)
                {
                    each_value(next, &mut |value| {
                        if matches!(value, Value::Variable(variable) if variable == copy) {
                            *value = Value::Variable(result.clone());
                        }
                    });
                    live.remove(copy);
                    if matches!(next, Block::Set(to, Value::Variable(from)) if to == from) {
                        // The function returns the result of the call as it is.
                        blocks.pop();
                        after_reading = None;
                    }
                    continue;
                }
            }
            let reads_once = reads_once(&mut block);
            match &mut block {
                Block::If(condition, body, otherwise) => {
                    let mut either = self.shorten(body, live.clone());
                    live = self.shorten(otherwise, live);
                    live.append(&mut either);
                    after_reading = reads_once.then(|| live.clone());
                    collect_reads(condition, &mut live);
                }
                Block::RepeatUntil(..) | Block::Repeat(..) => {
                    // How often to repeat is only worked out once, before the first round.
                    let mut at_check = live.clone();
                    if let Block::Repeat(_, body) = &block {
                        at_check.append(&mut needed_before_all(body, Live::new()));
                    } else {
                        at_check = needed_before(&block, live.clone());
                    }
                    after_reading = matches!(block, Block::Repeat(..)).then(|| at_check.clone());
                    live = needed_before(&block, live);
                    if let Block::RepeatUntil(_, body) | Block::Repeat(_, body) = &mut block {
                        self.shorten(body, at_check);
                    }
                }
                _ => {
                    if let Block::Set(variable, _) = &block {
                        live.remove(variable);
                    }
                    after_reading = reads_once.then(|| live.clone());
                    live = needed_before(&block, live);
                }
            }
            blocks.push(block);
        }
        blocks.reverse();
        live
    }

    /// The temporary variable that this block copies a result into, and that result, if that is what it does.
    fn copy<'b>(&self, block: &'b Block) -> Option<(&'b VarRef, &'b VarRef)> {
        match block {
            Block::Set(variable, Value::Variable(from))
                if self.results.contains(from) && self.temporaries.contains(variable) =>
            {
                Some((variable, from))
            }
            _ => None,
        }
    }
}

/// Whether a block reads all of its values before any other script can run, and never again.
fn reads_once(block: &mut Block) -> bool {
    let checks_again = match block {
        Block::RepeatUntil(..) => true,
        Block::Hook(hook) => blocks::needs_refresh(&hook.opcode) || blocks::is_unchecked(&hook.opcode),
        _ => false,
    };
    let mut waits = false;
    each_value(block, &mut |value| {
        waits |= matches!(value, Value::Hook(hook) if blocks::pauses(&hook.opcode));
    });
    !checks_again && !waits
}

/// Visits every value that a block reads itself, including the ones inside others. Leaves out the blocks it holds.
fn each_value(block: &mut Block, visit: &mut impl FnMut(&mut Value)) {
    match block {
        Block::Set(_, value)
        | Block::Change(_, value)
        | Block::Append(_, value)
        | Block::Remove(_, value)
        | Block::If(value, ..)
        | Block::Repeat(value, _)
        | Block::RepeatUntil(value, _) => each_part(value, visit),
        Block::Insert(_, position, value) | Block::Replace(_, position, value) => {
            each_part(position, visit);
            each_part(value, visit);
        }
        Block::Call { args, .. } => args.iter_mut().for_each(|arg| each_part(arg, visit)),
        Block::Hook(hook) => each_input(hook, visit),
        Block::Stop
        | Block::Jump(_)
        | Block::Restore(..)
        | Block::RemoveLast(_)
        | Block::Clear(_)
        | Block::Show(..) => {}
    }
}

fn each_input(hook: &mut HookBlock, visit: &mut impl FnMut(&mut Value)) {
    for (_, input) in &mut hook.inputs {
        let (HookInput::Value(_, value)
        | HookInput::Color(value)
        | HookInput::Field(value)
        | HookInput::Message(value)
        | HookInput::Menu { value, .. }) = input;
        each_part(value, visit);
    }
}

fn each_part(value: &mut Value, visit: &mut impl FnMut(&mut Value)) {
    visit(value);
    match value {
        Value::Number(_)
        | Value::Computed(_)
        | Value::Text(_)
        | Value::Variable(_)
        | Value::Param(_)
        | Value::Length(_) => {}
        Value::Not(value) | Value::Item(_, value) | Value::Contains(_, value) | Value::Position(_, value) => {
            each_part(value, visit);
        }
        Value::Operator(_, left, right) => {
            each_part(left, visit);
            each_part(right, visit);
        }
        Value::Hook(hook) => each_input(hook, visit),
    }
}

/// Removes the "stop this script" blocks at the end of a function, which ends there anyway.
pub fn drop_last_stop(blocks: &mut Vec<Block>) {
    match blocks.last_mut() {
        Some(Block::Stop) => {
            blocks.pop();
        }
        Some(Block::If(_, body, otherwise)) => {
            for branch in [body, otherwise] {
                // An empty `if` would look like a mistake in the editor.
                if branch.len() > 1 {
                    drop_last_stop(branch);
                }
            }
        }
        _ => {}
    }
}

/// Removes the custom blocks that no script gets to, such as those of functions that were copied to every call.
pub fn drop_uncalled(procedures: &mut Vec<Procedure>, scripts: &[EventScript]) {
    let mut called = BTreeSet::new();
    let mut waiting: Vec<&[Block]> = scripts.iter().map(|script| &script.body[..]).collect();
    while let Some(blocks) = waiting.pop() {
        for block in blocks {
            match block {
                Block::Call { proccode, .. } => {
                    if called.insert(proccode.clone()) {
                        let procedure = procedures.iter().find(|procedure| procedure.proccode == *proccode);
                        waiting.push(&procedure.expect("every call has a custom block").body);
                    }
                }
                Block::If(_, body, otherwise) => waiting.extend([&body[..], &otherwise[..]]),
                Block::RepeatUntil(_, body) | Block::Repeat(_, body) => waiting.push(body),
                _ => {}
            }
        }
    }
    procedures.retain(|procedure| called.contains(&procedure.proccode));
}
