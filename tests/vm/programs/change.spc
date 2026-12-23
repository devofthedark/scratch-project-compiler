// expect: a = 7, b = 5, c = 12, d = 2.5, e = 1, f = 8, g = 11, list = 2|1|30|4, calls = 2, spread = 6, depth = 6, missing = 2, text = 3, order = 7
let calls = 0;
let list = [1, 2, 3, 4];
let same = [0, 0, 0];
let depth = 0;
fn next() -> num { calls++; return calls; }
fn dive(num n) -> num {
    let own = n;
    if (n > 0) { own += dive(n - 1); }
    depth += 1;
    own += 0;
    return own;
}
on started {
    let a = 5; a += 2;
    let b = 5; b -= -1; b--;
    let c = 3; c *= 1 + 3;
    let d = 5; d /= 2;
    let e = -9; e %= 5;
    let f = 5--3;
    let g = 10; g++;
    list[0]++;
    list[next()]--;
    list[length(list) - 2] *= 10;
    // There is no such item, so nothing changes.
    list[9] += 1;
    // Each round reads and writes the same item, so the list grows by one in all.
    for (let i = 0; i < 6; i++) { same[random(0, 2)] += 1; }
    let spread = same[0] + same[1] + same[2];
    let own = dive(3);
    depth = own;
    let missing = list[20]; missing += 2;
    let text = num("2"); text++;
    let order = 5;
    order += next();
}
