// expect: first = 0|1|2, odd = 1|3|5, both = 1|3, grid = 00|10|11|20|21|22, found = 1, missing = -1, checks = 3, steps = 2, waited = 3, after = 1, sum = 9, deep = 2|1|0|0, once = 1, partly = 0|10|1|3|13, last = 4
num[] first = [];
num[] odd = [];
num[] both = [];
str[] grid = [];
num[] deep = [];
num[] partly = [];
let scores = [3, 12, 21];
let checks = 0;
let steps = 0;
fn below(num a, num b) -> bool { checks++; return a < b; }
fn step(num i) -> num { steps++; return i + 1; }
fn index(num wanted) -> num {
    let result = -1;
    for (let i = 0; i < length(scores); i++) {
        if (scores[i] == wanted) { result = i; break; }
    }
    return result;
}
// The loop of each call has its own `break`, although they share one variable.
fn dive(num left) {
    add(deep, left);
    for (let i = 0; i < 5; i++) {
        if (i == left) { break; }
        dive(left - 1 - i);
        if (left == 1) { continue; }
    }
}
on started {
    for (let i = 0; i < 10; i++) { if (i == 3) { break; } add(first, i); }
    for (let i = 0; i < 6; i++) { if (i % 2 == 0) { continue; } add(odd, i); }
    for (let i = 0; i < 9; i++) {
        if (i % 2 == 0) { continue; }
        if (i > 4) { break; }
        add(both, i);
    }
    for (let i = 0; i < 3; i++) {
        for (let j = 0; j < 9; j++) {
            if (j > i) { break; }
            add(grid, str(i) + str(j));
        }
    }
    let found = index(12);
    let missing = index(4);
    // Leaving the loop skips the last part and the check. Going on does not.
    for (let i = 0; below(i, 9); i = step(i)) { if (i == 1) { continue; } if (i == 2) { break; } }
    let waited = 0;
    while (true) { sleep(0.01); waited++; if (waited == 3) { break; } }
    let after = 0;
    while (true) { break; after = 9; }
    after++;
    let sum = 0;
    for (let i = 0; i < 5; i++) { if (i == 1) { continue; } else { sum += i; } }
    dive(2);
    let once = 0;
    while (once < 5) { once++; break; }
    // Jumps that only happen in some cases.
    for (let i = 0; i < 9; i++) {
        if (i > 0) {
            if (i == 2) { continue; }
            if (i == 4) { break; }
            if (i == 1) { add(partly, i); continue; }
            add(partly, i);
        } else { add(partly, i); }
        add(partly, i + 10);
    }
    let last = 0;
    for (last = 0; last < 9; last++) { if (last == 4) { break; } }
}
