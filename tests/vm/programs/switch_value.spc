// expect: name = easy, hard = hard, none = ?, once = 1, state = go, nested = b2, sum = 3, point = 4, cond = yes, chosen = b, known = two, fn_value = big, in_text = <one>, letter = vowel, word = A, picks = a
enum State { idle, running, done }
struct Point { num x; num y; }
const LEVEL = 2;
let name = "";
let hard = "";
let none = "";
let once = 0;
let state = "";
let nested = "";
let sum = 0;
let point = 0;
let cond = "";
let chosen = "";
let known = switch (LEVEL) { case 1 { "one" } case 2 { "two" } else { "many" } };
let fn_value = "";
let in_text = "";
let letter = "";
let word = "";
let picks = "";
let now = State.running;

fn level(num n) -> str { return switch (n) { case 1 { "easy" } case 2, 3 { "hard" } else { "?" } }; }
fn next() -> num { once++; return 5; }
fn note(str text) -> str { picks += text; return text; }
fn size(num n) -> str {
    return switch (true) { case n > 100 { "big" } case n > 10 { "medium" } else { "small" } };
}

on started {
    name = level(1);
    hard = level(3);
    none = level(9);
    let ignored = switch (next()) { case 1, 2, 3 { 0 } case 4 { 1 } case 5 { 2 } else { 3 } };
    state = switch (now) { case State.idle { "wait" } case State.running { "go" } case State.done { "stop" } };
    let a = 1;
    let b = 2;
    nested = switch (a) {
        case 1 { switch (b) { case 1 { "b1" } case 2 { "b2" } else { "b" } } }
        else { "a" }
    };
    sum = switch (a) { case 1 { 1 } else { 5 } } + switch (b) { case 1 { 1 } else { 2 } };
    let p = switch (b) { case 2 { Point(4, 0) } else { Point(0, 0) } };
    point = p.x;
    if (switch (a) { case 1 { true } else { false } }) { cond = "yes"; }
    chosen = switch (a) { case 1 { note("a") == "a" ? "b" : "c" } else { note("z") } };
    fn_value = size(500);
    in_text = "<${switch (a) { case 1 { "one" } else { "more" } }}>";
    letter = switch ("name"[1]) { case "a", "e", "i", "o", "u" { "vowel" } else { "other" } };
    word = switch (level(1)) { case "Easy" { "B" } case "easy" { "A" } else { "C" } };
}
