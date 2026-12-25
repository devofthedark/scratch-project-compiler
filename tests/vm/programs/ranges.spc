// expect: up = 0123, from = -2-101, none = , once = 3, calls = ab, nested = 00-01-10-11-, grown = 2, part = 0.5-1.5-, skipped = 02, tern = 01
let up = "";
let from = "";
let none = "";
let once = 0;
let calls = "";
let nested = "";
let grown = 0;
let part = "";
let skipped = "";
let tern = "";
let list = [1, 2];

fn first() -> num { calls += "a"; return 1; }
fn last() -> num { calls += "b"; return 4; }

fn through(num to) -> str {
    let text = "";
    for (num i in 0..to) { text += str(i); }
    return text;
}

on started {
    up = through(4);
    for (let i in -2..length(list)) { from += str(i); }
    for (let i in 5..2) { none += str(i); }
    for (let i in first()..last()) { once++; }
    for (let i in 0..2) { for (let j in 0..2) { nested += str(i) + str(j) + "-"; } }
    for (let i in 0..length(list)) { add(list, i); grown++; }
    for (let i in 0.5..2.5) { part += str(i) + "-"; }
    for (let i in 0..3) { if (i == 1) { continue; } skipped += str(i); }
    for (let i in 0..up == "0123" ? 2 : 3) { tern += str(i); }
}
