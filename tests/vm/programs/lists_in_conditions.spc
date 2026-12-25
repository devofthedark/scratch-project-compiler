// expect: a = 0, b = 1, c = 3, d = 9, e = 21, f = 6, g = 2, h = 4, i = 1, j = 3|7, k = 8, l = 5, m = 2, n = 10, o = 12, p = true, q = false, r = 3, s = 15
let calls = 0; let a = 0; let b = 0; let c = 0; let d = 0; let e = 0; let f = 0; let g = 0; let h = 0; let i = 0;
num[] j = []; let k = 0; let l = 0; let m = 0; let n = 0; let o = 0; let p = false; let q = true; let r = 0; let s = 0;
struct Pair { num[] first; num[] second; }
fn sum(num[] all) -> num { calls++; let t = 0; for (let v in all) { t += v; } return t; }
fn upto(num n) -> num[] { calls++; num[] r = []; for (let k = 1; k <= n; k++) { add(r, k); } return r; }
fn next() -> num { calls++; return calls; }
fn plus(num[] x, num[] y) -> num[] { let r = x; for (let v in y) { add(r, v); } return r; }
fn both(num[] x, num y, num[] z) -> num { return sum(x) * 100 + y * 10 + sum(z); }
fn has(num[] x, num y) -> bool { for (let v in x) { if (v == y) { return true; } } return false; }
fn spread(num first, num[] rest) -> num { return first * 10 + length(rest); }
on started {
    if (b == 1 && length(upto(3)) == 3) { a = 100; }
    a += calls;
    if (b == 0 || sum([1, 2]) == 3) { b += 1 + calls; }
    while (sum([c, 1]) < 4) { c++; }
    for (let x = sum([1, 2]); sum([x, 0]) < 9; x += sum([1, 1])) { d = x + 2; }
    e = sum([sum([1, 2]), sum([3]), sum(plus([4, 5], [6]))]);
    calls = 0;
    j = [next(), next()]; f = j[0] + j[1] + 3;
    g = length([1, 2, 3]) - index_of([5, 6], 6);
    wait_until(length(upto(g)) == 2); h = g + 2;
    i = both([0], 0, [1]);
    j = [sum([1, 2]), sum([3, 4])];
    k = spread(0, upto(3)) + spread(sum([0]), [1, 2]) + length(plus(upto(2), upto(1)));
    if (has([1, 2], 3)) { l = 1; } else if (has([4, 5], 5) && !has([], 1)) { l = 5; }
    repeat (sum([1, 1])) { m++; }
    let both_lists = Pair(upto(3), upto(1));
    n = sum(both_lists.first) + length(both_lists.first) + length(both_lists.second);
    both_lists = Pair(both_lists.second, both_lists.first);
    o = sum(both_lists.second) * 2 * length(both_lists.first);
    p = has(upto(4), 4) && has(upto(2), 1); q = has(upto(4), 5) || contains(upto(2), 9);
    r = upto(3)[length(upto(3)) - 1];
    s = sum(upto(2)) * sum(upto(1)) * 5;
}
