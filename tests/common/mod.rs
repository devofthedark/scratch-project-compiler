//! Reads the block graph of a Scratch target: checks that it is well formed and writes it as text.

use std::collections::BTreeSet;

use serde_json::{Map, Value};

/// The text form used by the `.blocks` fixtures. Panics if the graph is not something Scratch can load.
pub fn dump(blocks: &Map<String, Value>) -> String {
    let mut graph = Graph { blocks, seen: BTreeSet::new() };
    let mut scripts = Vec::new();
    let mut positions = BTreeSet::new();
    for (id, block) in blocks {
        if block["topLevel"] == true {
            assert!(block["parent"].is_null(), "{id} starts a script but has a parent");
            assert!(block["x"].is_number(), "{id} has no position");
            assert!(positions.insert(block["y"].as_u64().unwrap()), "{id} covers another script");
            scripts.push(graph.script(id, block));
        }
    }
    scripts.sort();
    let all: BTreeSet<&str> = blocks.keys().map(String::as_str).collect();
    let lost: Vec<_> = all.difference(&graph.seen).collect();
    assert!(lost.is_empty(), "blocks that nothing refers to: {lost:?}");
    scripts.concat()
}

/// Every variable or list mentioned by the blocks, as (identifier, name).
pub fn references(value: &Value, found: &mut BTreeSet<(String, String)>) {
    match value {
        Value::Array(items) => {
            if let [code, Value::String(name), Value::String(id)] = &items[..]
                && *code == 12
            {
                found.insert((id.clone(), name.clone()));
            }
            items.iter().for_each(|item| references(item, found));
        }
        Value::Object(map) => {
            for (key, value) in map {
                if let ("VARIABLE" | "LIST", [Value::String(name), Value::String(id)]) =
                    (key.as_str(), value.as_array().map_or(&[][..], Vec::as_slice))
                {
                    found.insert((id.clone(), name.clone()));
                }
                references(value, found);
            }
        }
        _ => {}
    }
}

struct Graph<'a> {
    blocks: &'a Map<String, Value>,
    seen: BTreeSet<&'a str>,
}

impl<'a> Graph<'a> {
    fn script(&mut self, id: &'a str, block: &'a Value) -> String {
        self.seen.insert(id);
        let mut out = String::new();
        if block["opcode"] == "procedures_definition" {
            let prototype = block["inputs"]["custom_block"][1].as_str().unwrap();
            let (prototype_id, prototype) = self.visit(prototype, id);
            assert_eq!(prototype["shadow"], true);
            let mutation = &prototype["mutation"];
            let list =
                |key: &str| -> Vec<String> { serde_json::from_str(mutation[key].as_str().unwrap()).unwrap() };
            let (ids, names) = (list("argumentids"), list("argumentnames"));
            assert_eq!(ids.len(), names.len());
            assert_eq!(ids.len(), list("argumentdefaults").len());
            assert_eq!(ids.len(), prototype["inputs"].as_object().unwrap().len());
            for (id, name) in ids.iter().zip(&names) {
                let reporter = prototype["inputs"][id][1].as_str().unwrap();
                let (_, reporter) = self.visit(reporter, prototype_id);
                assert_eq!(reporter["shadow"], true);
                assert_eq!(reporter["fields"]["VALUE"][0], name.as_str());
            }
            let warp = if mutation["warp"] == "true" { " at once" } else { "" };
            out += &format!("define {} ({}){warp}\n", mutation["proccode"], names.join(", "));
        } else {
            out += &format!("{}\n", self.block(id, block));
        }
        self.stack(&block["next"], id, 1, &mut out);
        out
    }

    fn visit(&mut self, id: &str, parent: &str) -> (&'a str, &'a Value) {
        let (id, block) = self.blocks.get_key_value(id).unwrap_or_else(|| panic!("missing block {id}"));
        assert!(self.seen.insert(id), "{id} is used twice");
        assert_eq!(block["parent"], parent, "wrong parent for {id}");
        assert_eq!(block["topLevel"], false);
        (id, block)
    }

    fn stack(&mut self, first: &Value, parent: &str, depth: usize, out: &mut String) {
        let mut parent = parent.to_owned();
        let mut next = first;
        while let Some(id) = next.as_str() {
            let (id, block) = self.visit(id, &parent);
            *out += &format!("{}{}\n", "  ".repeat(depth), self.block(id, block));
            if let Some(inner) = block["inputs"].get("SUBSTACK") {
                self.stack(&inner[1], id, depth + 1, out);
            }
            if let Some(inner) = block["inputs"].get("SUBSTACK2") {
                assert_eq!(block["opcode"], "control_if_else");
                *out += &format!("{}else\n", "  ".repeat(depth));
                self.stack(&inner[1], id, depth + 1, out);
            }
            next = &block["next"];
            let is_cap =
                block["opcode"] == "control_delete_this_clone" || block["mutation"]["hasnext"] == "false";
            assert!(next.is_null() || !is_cap, "a block follows one that nothing fits below");
            parent = id.to_owned();
        }
        assert!(next.is_null(), "`next` must be an identifier or null, not {next}");
    }

    fn block(&mut self, id: &str, block: &'a Value) -> String {
        if block["opcode"] == "control_stop" {
            let stops_others = block["fields"]["STOP_OPTION"][0] == "other scripts in sprite";
            assert_eq!(block["mutation"]["hasnext"], stops_others.to_string());
        }
        if block["opcode"] == "procedures_call" {
            let ids: BTreeSet<String> =
                serde_json::from_str(block["mutation"]["argumentids"].as_str().unwrap()).unwrap();
            assert!(ids.iter().eq(block["inputs"].as_object().unwrap().keys()), "{id}: wrong argument ids");
        }
        let mut parts = Vec::new();
        for (key, input) in block["inputs"].as_object().unwrap() {
            if !key.starts_with("SUBSTACK") {
                // These slots hold a condition, which has nothing to show when it is taken out.
                let is_condition = key == "CONDITION"
                    || (key.starts_with("OPERAND")
                        && ["operator_not", "operator_and", "operator_or"]
                            .contains(&&*text(&block["opcode"])));
                let expected = if is_condition { &[2][..] } else { &[1, 3] };
                assert!(expected.iter().any(|kind| input[0] == *kind), "{id}: wrong input kind for {key}");
                assert_eq!(
                    input[2].is_null(),
                    input[0] != 3,
                    "{id}: {key} needs a default only under a block"
                );
                if let Some(menu) = input[2].as_str() {
                    let (_, menu) = self.visit(menu, id);
                    assert_eq!(menu["shadow"], true);
                }
                parts.push(format!("{key}={}", self.input(input, id)));
            }
        }
        for (key, field) in block["fields"].as_object().unwrap() {
            let plain = matches!(key.as_str(), "VARIABLE" | "LIST");
            parts.push(format!("{key}={}", if plain { text(&field[0]) } else { field[0].to_string() }));
        }
        parts.sort();
        if block["opcode"] == "procedures_call" {
            parts.insert(0, block["mutation"]["proccode"].to_string());
        }
        parts.insert(0, text(&block["opcode"]));
        parts.join(" ")
    }

    fn input(&mut self, input: &'a Value, parent: &str) -> String {
        let (kind, value) = (&input[0], &input[1]);
        if let Some(id) = value.as_str() {
            let (id, block) = self.visit(id, parent);
            assert_eq!(block["shadow"], *kind == 1, "wrong input kind for {id}");
            assert!(block["next"].is_null());
            if block["opcode"] == "argument_reporter_string_number" {
                return format!("@{}", text(&block["fields"]["VALUE"][0]));
            }
            return format!("({})", self.block(id, block));
        }
        match value[0].as_u64().unwrap() {
            12 => {
                assert!(*kind == 3 || *kind == 2, "a variable covers the slot's default");
                format!("${}", text(&value[1]))
            }
            10 => value[1].to_string(),
            9 => format!("color {}", text(&value[1])),
            11 => format!("message {}", value[1]),
            // Scratch keeps numbers and texts apart, and only the compiler's own results are numbers.
            _ if value[1].is_number() => format!("#{}", value[1]),
            _ => text(&value[1]),
        }
    }
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_else(|| panic!("{value} is not a string")).to_owned()
}
