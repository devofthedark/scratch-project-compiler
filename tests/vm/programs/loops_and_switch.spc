// expect: total = 60, names = a-b-c-, rounds = 10, stopped = 4, endless = 5, kind = few, text = two, other = none, odd = 9, points = 21, nothing = 0, once = 1, d = 13, e = 111, nested = 12, half = 3, worked_out = 17
struct Point { num x; num y; }
let total = 0; let names = ""; let rounds = 0; let stopped = 0; let endless = 0; let kind = ""; let text = "";
let other = ""; let odd = 0; let points = 0; let nothing = 0; let once = 0; let d = 0; let e = 0; let nested = 0;
let half = 0; let worked_out = 0;
num[] all = [10, 20, 30];
fn number() -> num { once++; return 2; }
fn more(num a, num b = 3, num c = 10 * 10) -> num { return a + b + c; }
fn times(num n) -> num { return n * 2; }
on started {
    for (let n in all) { total += n; }
    for (str s in ["a", "b", "c"]) { names += s + "-"; }
    repeat (10) { rounds++; }
    repeat (times(3)) { if (stopped == 4) { break; } stopped++; }
    forever { endless++; if (endless == 5) { break; } }
    switch (number()) {
        case 0 { kind = "none"; }
        case 1, 2, 3 { kind = "few"; }
        else { kind = "many"; }
    }
    switch ("Two") {
        case "one" { text = "one"; }
        case "two" { text = "wrong"; }
        case "Two" { text = "two"; }
    }
    switch (d) { case 5 { other = "five"; } else { other = "none"; } }
    for (let n in [1, 2, 3, 4, 5]) { if (n % 2 == 0) { continue; } odd += n; }
    for (let p in [Point(1, 2), Point(3, 4), Point(5, 6)]) { p.x += 0; points += p.x + p.y; }
    num[] empty = [];
    for (let n in empty) { nothing++; }
    d = more(1, 2, 10);
    e = more(8);
    repeat (3) { repeat (2) { for (let x in [1, 1]) { nested += x; } } }
    repeat (2.5) { half++; if (half > 100) { break; } }
    repeat (3 * 2) { worked_out++; }
    repeat (times(4)) { worked_out++; }
    repeat (2.5) { worked_out++; }
    repeat (-3) { worked_out = 100; }
}
