//! Finds numbers of items that a list never has, as in `a[9]` for a list with two items.
//!
//! Scratch does nothing for these, which is easy to miss. This only knows how many items a list can have if nothing in
//! the project adds one, so that everything in it was written out.

use std::collections::BTreeMap;

use crate::diagnostics::Span;
use crate::instances::{Change, each_statement};
use crate::sema::{Call, FunctionBody, Initial, Scope, Script, Source, Stmt, VarId};

/// The most items that a list can have, or nothing if that is not clear.
type Most = Option<usize>;

/// A place in a script with a written-out number for an item.
#[derive(Debug)]
pub struct ItemUse {
    /// The list, as the script writes it.
    pub list: String,
    pub index: usize,
    pub span: Span,
    /// Whether it is in a function of the stage, though this is the script of a sprite.
    pub from_stage: bool,
    pub most: MostItems,
}

#[derive(Debug)]
pub enum MostItems {
    /// Only this script can change the list.
    Known(usize),
    /// Depends on what other scripts do with the stage's list of this name.
    Shared(String),
}

#[derive(Debug, Default)]
pub struct Items {
    pub uses: Vec<ItemUse>,
    /// What the script does with the stage's lists, by name.
    shared: BTreeMap<String, Most>,
}

/// `script` has no placeholders any more.
pub fn find(script: &Script, is_stage: bool) -> Items {
    let shared = if is_stage { Scope::TopLevel } else { Scope::Stage };
    let mut finder = Finder { most: BTreeMap::new(), copies: Vec::new() };
    for (id, value) in &script.initial {
        if let Initial::List(items) = value {
            finder.fill(*id, Some(items.len()));
        }
    }
    let functions = script.functions.iter().filter_map(|function| match &function.body {
        FunctionBody::Block { statements } => Some(statements),
        FunctionBody::Binding(_) => None,
    });
    for statements in functions.chain(script.events.iter().map(|event| &event.body)) {
        each_statement(&mut statements.clone(), &mut finder);
    }
    let Finder { mut most, copies } = finder;
    let is_shared = |id: &VarId| script.variables[id.0].scope == shared;
    loop {
        let mut has_changed = false;
        for (from, to) in &copies {
            let copied = if is_shared(from) { None } else { most.get(from).copied().flatten() };
            let known = most.entry(*to).or_insert(Some(0));
            let longer = known.zip(copied).map(|(known, copied)| known.max(copied));
            has_changed |= longer != *known;
            *known = longer;
        }
        if !has_changed {
            break;
        }
    }
    let uses = script.item_uses.iter().filter_map(|item| {
        let most = if is_shared(&item.list) {
            MostItems::Shared(script.variables[item.list.0].name.clone())
        } else {
            MostItems::Known(most.get(&item.list).copied().flatten()?)
        };
        let (list, index) = (item.name.clone(), item.index);
        Some(ItemUse { list, index, span: item.span, from_stage: item.from_stage, most })
    });
    let uses = uses.collect();
    let changed = most.iter().filter(|(id, _)| is_shared(id));
    let shared = changed.map(|(id, most)| (script.variables[id.0].name.clone(), *most)).collect();
    Items { uses, shared }
}

/// The most items that the list can have, if that is clear from what all scripts do.
pub fn most(item: &ItemUse, scripts: &[&Items]) -> Most {
    match &item.most {
        MostItems::Known(most) => Some(*most),
        MostItems::Shared(name) => {
            let found: Option<Vec<usize>> =
                scripts.iter().filter_map(|items| items.shared.get(name).copied()).collect();
            found?.into_iter().max()
        }
    }
}

struct Finder {
    most: BTreeMap<VarId, Most>,
    /// The lists that become a copy of another: that one, and the copy.
    copies: Vec<(VarId, VarId)>,
}

impl Finder {
    fn fill(&mut self, list: VarId, items: Most) {
        let known = self.most.entry(list).or_insert(Some(0));
        *known = known.zip(items).map(|(known, items)| known.max(items));
    }
}

impl Change for Finder {
    fn call(&mut self, call: &mut Call) {
        // These are copied without a statement that shows it.
        for (own, given) in &call.passed {
            self.fill(*own, None);
            self.fill(*given, None);
        }
    }

    fn statement(&mut self, statement: &mut Stmt) {
        match statement {
            Stmt::Fill(lists, items) => lists.iter().for_each(|list| self.fill(*list, Some(items.len()))),
            Stmt::Add(lists, _) | Stmt::Insert(lists, ..) => {
                lists.iter().for_each(|list| self.fill(*list, None));
            }
            Stmt::Store(stored) => {
                for stored in stored {
                    match &stored.value {
                        Source::Value(_) => {}
                        Source::Items(items) => {
                            stored.ids.iter().for_each(|list| self.fill(*list, Some(items.len())));
                        }
                        Source::List(from) => {
                            self.copies.extend(from.iter().copied().zip(stored.ids.iter().copied()));
                        }
                    }
                }
            }
            _ => {}
        }
    }
}
