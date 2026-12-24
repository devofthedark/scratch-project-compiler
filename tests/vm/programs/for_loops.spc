// expect: up = 0|1|2|3, down = 3|2|1, never = 0, n = 160, total = 36, pairs = 00|10|11|20|21|22, found = 2, missing = -1, checks = 4, depth = 2|1|0|0
num[] up = [];
num[] down = [];
str[] pairs = [];
num[] depth = [];
let scores = [3, 12, 21];
let checks = 0;
fn below(num a, num b) -> bool { checks = checks + 1; return a < b; }
fn index(num wanted) -> num {
    for (let i = 0; i < length(scores); i = i + 1) {
        if (scores[i] == wanted) { return i; }
    }
    return -1;
}
// Each call has its own `i`, although Scratch has only one.
fn dive(num left) {
    add(depth, left);
    for (let i = 0; i < left; i = i + 1) { dive(left - 1 - i); }
}
on started {
    for (let i = 0; i < 4; i = i + 1) { add(up, i); }
    for (let i = 3; i > 0; i = i - 1) { add(down, i); }
    let never = 0;
    for (let i = 5; i < 5; i = i + 1) { never = 1; }
    // A variable from before the loop keeps its value.
    let n = 0;
    for (n = 5; n < 100; n = n * 2) { }
    let total = 0;
    for (let i = 0; i < length(scores); i = i + 1) { total = total + scores[i]; }
    for (let i = 0; i < 3; i = i + 1) {
        for (let j = 0; j <= i; j = j + 1) { add(pairs, str(i) + str(j)); }
    }
    let found = index(21);
    let missing = index(4);
    for (let i = 0; below(i, 3); i = i + 1) { }
    dive(2);
}
