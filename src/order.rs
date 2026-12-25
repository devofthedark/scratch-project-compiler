//! Puts functions in an order in which they only call ones that come before them, or that call them back.
//!
//! Scripts can declare functions in any order, but most of the compiler wants to know about a function before it looks at
//! what calls it. Functions that call each other in a circle end up next to each other, and know about it.

use std::collections::BTreeSet;

use crate::instances::{Change, each_in_hook, each_statement};
use crate::sema::{Call, EventScript, Function, FunctionBody, FunctionId, Scope, Variable};

/// Functions stay where they are if they can.
pub fn arrange(functions: &mut Vec<Function>, variables: &mut [Variable], events: &mut [EventScript]) {
    let circles = circles(functions);
    let mut places = vec![0; functions.len()];
    for (place, id) in circles.iter().flatten().enumerate() {
        places[*id] = place;
    }
    let mut start = 0;
    let mut cycles = Vec::new();
    for circle in &circles {
        let is_circle = circle.len() > 1 || functions[circle[0]].calls.contains(&circle[0]);
        for _ in circle {
            cycles.push(if is_circle { (start..start + circle.len()).collect() } else { BTreeSet::new() });
        }
        start += circle.len();
    }
    let mut moved: Vec<(usize, Function)> = places.iter().copied().zip(functions.drain(..)).collect();
    moved.sort_by_key(|(place, _)| *place);
    functions.extend(moved.into_iter().map(|(_, function)| function));
    renumber(functions, variables, events, &places);
    functions.iter_mut().zip(cycles).for_each(|(function, cycle)| function.cycle = cycle);
}

/// Changes everything that refers to functions once these have moved. `places` has the new place for each old one.
pub fn renumber(
    functions: &mut [Function],
    variables: &mut [Variable],
    events: &mut [EventScript],
    places: &[usize],
) {
    let mut order = Order(places);
    for function in functions {
        function.calls = function.calls.iter().map(|id| places[*id]).collect();
        match &mut function.body {
            FunctionBody::Block { statements } => each_statement(statements, &mut order),
            FunctionBody::Binding(hook) => each_in_hook(hook, &mut order),
        }
    }
    for event in events {
        event.calls = event.calls.iter().map(|id| places[*id]).collect();
        each_statement(&mut event.body, &mut order);
    }
    for variable in variables {
        match &mut variable.scope {
            Scope::Function(FunctionId(id)) => *id = places[*id],
            // These are left over once every version of a function has its own, and nothing uses them then.
            Scope::Placeholder(FunctionId(id)) => *id = places.get(*id).copied().unwrap_or(*id),
            _ => {}
        }
    }
}

/// The functions that call each other in a circle, and each of the others on its own. What one calls comes before it.
pub fn circles(functions: &[Function]) -> Vec<Vec<usize>> {
    let mut search = Search {
        functions,
        found: vec![None; functions.len()],
        lowest: vec![0; functions.len()],
        open: Vec::new(),
        is_open: vec![false; functions.len()],
        count: 0,
        circles: Vec::new(),
    };
    for id in 0..functions.len() {
        if search.found[id].is_none() {
            search.visit(id);
        }
    }
    search.circles
}

/// Tarjan's algorithm.
struct Search<'a> {
    functions: &'a [Function],
    /// When each one was found.
    found: Vec<Option<usize>>,
    /// The earliest one that each can reach and that is still open.
    lowest: Vec<usize>,
    open: Vec<usize>,
    is_open: Vec<bool>,
    count: usize,
    circles: Vec<Vec<usize>>,
}

impl Search<'_> {
    fn visit(&mut self, id: usize) {
        let functions = self.functions;
        self.found[id] = Some(self.count);
        self.lowest[id] = self.count;
        self.count += 1;
        self.open.push(id);
        self.is_open[id] = true;
        for &called in &functions[id].calls {
            match self.found[called] {
                None => {
                    self.visit(called);
                    self.lowest[id] = self.lowest[id].min(self.lowest[called]);
                }
                Some(found) if self.is_open[called] => self.lowest[id] = self.lowest[id].min(found),
                Some(_) => {}
            }
        }
        if self.found[id] == Some(self.lowest[id]) {
            let start = self.open.iter().position(|open| *open == id).expect("it is still open");
            let mut circle = self.open.split_off(start);
            circle.iter().for_each(|id| self.is_open[*id] = false);
            circle.sort_unstable();
            self.circles.push(circle);
        }
    }
}

/// Changes calls to where the functions are now.
struct Order<'a>(&'a [usize]);

impl Change for Order<'_> {
    fn call(&mut self, call: &mut Call) {
        call.function = FunctionId(self.0[call.function.0]);
    }
}
