// expect: a = 1|2|3|1|2|3, b = 2|2, c = 3, d = 2, e = 10, f = 6, g = 1 2/1 2/1 2/, h = 1 1/, i = 15, j = 5|4|3|2|1, k = 1, l = 30, m = 4, n = 3 3/3/, o = 96, p = 8, q = 2 3/, r = 3|2|1, s = 1|2, t = 7, u = a, v = 2, w = 9
num[] a = [1, 2, 3]; num[] b = [2]; let c = 0; let d = 0; let e = 0; let f = 0; let g = ""; let h = ""; let i = 0;
num[] j = []; let k = 0; let l = 0; let m = 0; let n = ""; let o = 0; let p = 0; let q = ""; num[] r = []; num[] s = [];
let t = 0; let u = ""; let v = 0; let w = 0;
num[][] grid = [[1, 2]];
num[] tree = [1, 2, 3, 4, 5];
num[] stack = [];
fn joined(num[] x, num[] y) -> num[] { let all = x; for (let n in y) { add(all, n); } return all; }
fn same(num[] x) -> num[] { return x; }
fn shown(num[][] g) -> str { let out = ""; for (let row in g) { let gap = ""; for (let c in row) { out += gap + str(c); gap = " "; } out += "/"; } return out; }
fn down_to(num n) -> num[] { if (n == 0) { return stack; } add(stack, n); return down_to(n - 1); }
fn walk(num[] all, num depth) -> num { let t = 0; for (let n in all) { t += n * 0 + 1; if (depth > 0 && n == 1) { t += walk(all, depth - 1); } } return t; }
fn tries(num depth) -> num { let t = 0; repeat (depth) { t++; if (t > 100) { break; } t += tries(depth - 1); } return t; }
fn choose(num n) -> num { switch (n + 0) { case 0 { return 1; } case 1, 2 { let x = choose(n - 1); return x + n; } else { return choose(n - 1) * n; } } }
fn quick(num[] all) -> num [no_refresh] { let t = 0; for (let n in all) { t += n; } return t; }
fn both(num[][] g, num[] row) -> num { return length(g) * 10 + length(row) + g[0][0]; }
fn rows(num[][] g) -> num[][] { return g; }
fn first(num[] x) -> num { return x[0]; }
fn swap(ref num x, ref num y) { let z = x; x = y; y = z; }
fn copy_all(num[] from, num[] to) { to = from; }
fn letters(str text) -> str[] { str[] all = []; for (let i = 1; i <= length(text); i++) { add(all, letter_of(i, text)); } return all; }
on started {
    a = a; a = joined(a, a);
    b = [b[0], length(b) + 1];
    let x = [1, 2, 3]; let y = x; add(y, 4); remove(x, 0); add(x, 9);
    c = length(x); d = x[0];
    e = quick([1, 2, 3, 4]);
    f = quick(same([1, 2])) + quick(same(same([3])));
    add(grid, grid[0]); add(grid, grid[1]);
    g = shown(grid);
    num[][] small = [[1]]; add(small[0], small[0][0]); h = shown(small);
    i = walk(tree, 2);
    j = down_to(5);
    k = first(rows(grid)[0]);
    l = both(grid, grid[0]) - 3;
    m = tries(2);
    num[][] made = [[3]]; insert(made, 0, joined(made[0], made[0])); n = shown(made);
    o = choose(4) * 2;
    p = quick(joined([1], [3, 4]));
    num[][] sw = [[3, 2]]; swap(sw[0][0], sw[0][1]); q = shown(sw);
    copy_all([3, 2, 1], r);
    for (let nn in [1, 2]) { if (nn == 2) { s = [1, nn]; } }
    for (let nn in [5, 6, 7]) { if (nn < 7) { continue; } t = nn; break; }
    u = letters("abc")[0]; v = index_of(letters("abc"), "c");
    let count = 0; forever { count++; if (count > 8) { break; } } w = count;
}
