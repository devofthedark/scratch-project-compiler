// Files that are imported can have variables. The ones of the stage's files are shared, and every sprite that imports
// another file has its own.
// expect: total = 7, best = 9, log = a|b|c|d, out = 7 2 4, count = 100, cat.mine = 2, cat.steps = 2, cat.start = 5, dog.mine = 1, dog.steps = 1, dog.seen = 1 2 51
import "lib/score.spc";
let out = "";
num count = 100;
on started {
    add_points(3);
    note("a");
    send_and_wait("cat");
    send_and_wait("dog");
    out = str(total) + " " + str(calls()) + " " + str(length(log));
}
//// file lib/score.spc
import "log.spc";
num total = 0;
keep num best = 9;
// The script has one with this name too.
private num count = 0;
fn add_points(num points) { total += points; count++; }
fn calls() -> num { return count; }
//// file lib/log.spc
str[] log = [];
fn note(str text) { add(log, text); }
//// file walk.spc
const FIRST = 5;
num steps = 0;
num start = FIRST;
private num[] turns = [];
fn walk() -> num { steps++; add(turns, steps); return length(turns); }
//// sprite cat
import "../walk.spc";
let mine = 0;
on received("cat") {
    walk();
    mine = walk();
    add_points(4);
    note("b");
    note("c");
}
//// sprite dog
import "../walk.spc";
let mine = 0;
let seen = "";
// Hides the one of the stage here.
private let count = 50;
on received("dog") {
    mine = walk();
    note("d");
    seen = str(steps) + " " + str(cat.steps);
    count++;
    seen += " " + str(count);
}
