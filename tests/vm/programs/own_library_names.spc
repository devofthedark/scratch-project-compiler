// A script's own functions come before the ones of the library, also if those take or return lists.
// expect: result = 4, list = 1, text = a+b, picked = 3
let result = 0;
let text = "";
let picked = 0;
num[] list = [];

fn split(str a, str b) -> num { return length(a) + length(b); }
fn pop(num a) -> num { return a + 1; }
fn sort(num[] l) { add(l, 1); }
fn join(str a, str b) -> str { return a + "+" + b; }
fn random(num a, num b) -> num { return a + b; }

on started {
    result = split("a", "b") + pop(1);
    sort(list);
    sort([]);
    text = join("a", "b");
    picked = random(1.0, 2.0);
}
