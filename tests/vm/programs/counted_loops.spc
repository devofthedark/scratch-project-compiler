// Loops between written-out numbers become "repeat" blocks, and give the same results as checking each round.
// expect: up = 0|1|2, down = 3|1|-1, skipped = 1|3, after = 4, none = 0, nested = 12, left = 2, jumped = 0|1|5, rounds = 6, deep = 0|1|0|0|1|1, first = 2, turns = a0|b0|a1|b1|a2|b2, tenths = 11
num[] up = [];
num[] down = [];
num[] skipped = [];
num[] jumped = [];
num[] deep = [];
str[] turns = [];
let after = 0;
let none = 0;
let nested = 0;
let left = 0;
let rounds = 0;
let first = 0;
let tenths = 0;
fn dive(num n) {
    for (let i = 0; i < 2; i++) { if (n > 0) { dive(n - 1); } add(deep, i); }
}
fn find(num wanted) -> num {
    for (let i = 0; i < 9; i++) { if (i == wanted) { return i; } }
    return -1;
}
on started {
    for (let i = 0; i < 3; i++) { add(up, i); }
    for (let i = 3; i >= -1.5; i -= 2) { add(down, i); }
    for (let i = 0; i <= 3; i++) { if (i % 2 == 0) { continue; } add(skipped, i); }
    let last = 0;
    for (last = 0; last < 4; last++) { }
    after = last;
    for (let i = 5; i < 5; i++) { none++; }
    for (let i = 0; i < 3; i++) { for (let j = 0; j < 4; j++) { nested++; } }
    for (let i = 0; i < 9; i++) { if (i == 2) { left = i; break; } }
    for (let i = 0; i < 6; i++) { if (i == 2) { i = 5; } add(jumped, i); }
    for (let i = 0; i < 6; i++) { rounds++; }
    dive(1);
    first = find(2);
    for (let i = 0; i < 1; i += 0.1) { tenths++; }
}
// Scripts still take turns after each round.
on started { for (let i = 0; i < 3; i++) { add(turns, "a" + str(i)); } }
on started { for (let i = 0; i < 3; i++) { add(turns, "b" + str(i)); } }
