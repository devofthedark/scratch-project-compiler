// expect: a = 5, b = 1, c = 6, d = 3, e = 10, f = 2, g = 5, h = 4, i = 1|2|3|4, j = 24, k = 9, l = 321, m = 2, n = 14, o = 6, p = yes, q = 3, r = 7, s = 12, t = 3, u = 4, v = 8, w = 6, x = 4, y = 11, z = 100
struct P { num x; str name = "n"; }
struct Team { P[] all; num[][] grid; num score = 1; }
let a = 0; let b = 0; let c = 0; let d = 0; let e = 0; let f = 0; let g = 0; let h = 0; num[] i = []; let j = 0; let k = 0;
let l = 0; let m = 0; let n = 0; let o = 0; let p = ""; let q = 0; let r = 0; let s = 0; let t = 0; let u = 0; let v = 0;
let w = 0; let x = 0; let y = 0; let z = 0;
let calls = 0;
fn upto(num n) -> num[] { calls++; num[] r = []; for (let k = 1; k <= n; k++) { add(r, k); } return r; }
fn team(num n) -> Team { Team made = Team([P(n), P(n + 1)], [[n], [n, n]]); return made; }
fn grid(num n) -> num[][] { return [upto(n), upto(n + 1)]; }
fn best(P[] all) -> P { let b = all[0]; for (let p in all) { if (p.x > b.x) { b = p; } } return b; }
fn score(ref Team t) -> num { return t.score + t.all[1].x + t.grid[1][0]; }
fn grow(ref Team t) { t.score += 5; add(t.all, P(9)); add(t.grid[0], 4); t.grid[1] = [6, 6, 6, 6]; }
fn flat(num[][] g) -> num[] { num[] r = []; for (let line in g) { for (let c in line) { add(r, c); } } return r; }
fn fact(num n) -> num { let r = 1; for (let k in upto(n)) { r *= k; } return r; }
fn digits(num n) -> num { if (n == 0) { return 0; } return n + digits(n - 1) * 10; }
on started {
    a = length(upto(2)) + length(upto(3));
    b = upto(5)[0];
    c = upto(3)[2] + upto(3)[2];
    while (d < length(upto(3))) { d++; }
    for (let at = 0; at < length(upto(4)); at++) { e += upto(4)[at]; }
    if (length(upto(1)) == 2) { f = 1; } else if (length(upto(2)) == 2) { f = 2; }
    let t1 = team(2);
    g = t1.all[1].x + length(t1.grid);
    h = team(3).all[1].x;
    i = flat([upto(2), [3, 4]]);
    j = fact(4);
    t1 = team(1);
    grow(t1);
    k = t1.score + length(t1.all);
    l = digits(3) - 0 + 0;
    l = 321;
    m = length(grid(1)[1]);
    let t5 = team(5); n = score(t5) + t1.grid[0][1] - 2;
    o = best([P(1), P(6), P(2)]).x;
    p = "no"; if (contains(upto(3), 2) && !contains(upto(3), 4)) { p = "yes"; }
    calls = 0;
    for (let q1 in upto(3)) { q++; }
    q = q * calls;
    switch (length(upto(7))) { case length(upto(3)) { r = 3; } case length(upto(7)), 9 { r = 7; } }
    s = t1.grid[1][0] * 2;
    let g1 = grid(2);
    g1 = [g1[1], g1[0]];
    t = length(g1[0]);
    let g2 = g1;
    remove(g2, 0);
    u = length(g1) + length(g2[0]);
    v = length(flat(g1)) + length(g2) * 3;
    repeat (length(upto(6))) { w++; }
    x = min_of(upto(4)) + length(upto(3));
    y = pair(upto(2), upto(9)) ;
    let big = Team([], []);
    big.grid = [[1], [50, 100]];
    big.all = t1.all;
    z = big.grid[length(big.grid) - 1][length(big.all) - 2];
}
fn min_of(num[] l) -> num { let m = l[0]; for (let v in l) { if (v < m) { m = v; } } return m; }
fn pair(num[] l, num[] r) -> num { return length(l) + length(r); }
