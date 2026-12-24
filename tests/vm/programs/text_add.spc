// `+` and `+=` join texts, and add numbers. Which one it is depends on the types, not on what a text looks like.
// answers: "5"
// expect: a = 12, b = 3, c = 1+2 is 3, d = 07, e = false, f = 51, g = 6, h = abc, i = x10, names = Ann!|Bo|c12, calls = 1, j = <>, k = nn, l = true!
str[] names = ["Ann", "Bo", "c"];
let calls = 0;
let h = "a";
fn next() -> num { calls++; return calls; }
fn more() -> str { h += "b"; return "c"; }
on started {
    let a = "1" + "2";
    let b = 1 + 2;
    let c = "1+2 is " + str(1 + 2);
    let d = "0" + "7";
    let e = d == "7";
    ask_wait("How old are you?");
    let f = answer() + "1";
    let g = num(answer()) + 1;
    // As with numbers, the call runs first.
    h += more();
    let i = "x"; i += str(5 + 5);
    names[0] += "!";
    // The position is only worked out once.
    names[next() + 1] += "1" + "2";
    // There is no such item, so nothing changes.
    names[9] += "x";
    let j = "<" + names[9] + ">";
    let k = "";
    for (let n = 0; n < 2; n++) { k += "n"; }
    let l = str(true) + "!";
}
