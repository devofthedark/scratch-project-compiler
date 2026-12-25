// What functions that call themselves pass on: their own lists and variables, items of these, and what they were given.
// expect: r = 1.11/1.11/2.3320/1.2210/1.11/1.11/4;1.11/1.11/5;|1 2 3 1 1 |7 2 .
// expect: q = 616|20|6aaaab1b2b3, a = 0:1 11:3 23:3 33:3 104<3 103<2 102<1 101, g = 41 41 32 2
struct P { num x; str[] tags; }
let r = "";
let q = "";
let a = "";
let g = "";
num[] one = [1, 2];
num[] two = [7];

fn f(num[] x, num[] y, num n) {
    if (n == 0) { return; }
    let l = [n, n];
    add(x, n);
    other(l, x, n - 1);
    for (let i in l) { r += str(i); }
    r += "/";
    if (n > 1) {
        f(y, x, n - 1);
        f(l, y, n - 2);
        f(l, l, 1);
        r += str(length(l)) + ";";
    }
}
fn other(num[] a, num[] b, num n) {
    let k = [100];
    if (n > 0) {
        add(a, n * 10);
        f(k, a, n - 1);
        f(b, k, n - 1);
    }
    r += str(length(k)) + ".";
}
fn double(ref num n, num d) {
    let m = n + 1;
    if (d > 0) { double(m, d - 1); double(m, d - 1); }
    n = m * 2;
}
fn items(ref num n, num d) {
    let ms = [n, n + 1];
    if (d > 0) { items(ms[1], d - 1); items(ms[0], d - 1); }
    n = ms[0] + ms[1];
}
fn structs(ref P p, num d) {
    let own = P(d, ["a"]);
    if (d > 0) { structs(own, d - 1); add(own.tags, "b" + str(d)); }
    p.x += own.x;
    for (let t in own.tags) { add(p.tags, t); }
}
fn args(num[] x, num v, num d) {
    a += str(v) + ":" + str(length(x)) + " ";
    if (d > 0) {
        let l = [x[0] + 1, 5, 6];
        args(l, x[0] * 10 + length(x), d - 1);
        a += str(l[0]) + "<" + str(x[0]) + " ";
    }
    x[0] += 100;
}
fn grid(num[][] m, num d) {
    if (d == 0) { return; }
    num[][] k = m;
    add(k, [d]);
    grid(k, d - 1);
    g += str(length(k)) + str(k[length(k) - 1][0]) + " ";
    add(m, [d, d]);
}
on started {
    f(one, two, 3);
    r += "|";
    for (let i in one) { r += str(i) + " "; }
    r += "|";
    for (let i in two) { r += str(i) + " "; }
    r += ".";

    let m = 1;
    double(m, 2);
    let n = 1;
    items(n, 2);
    let p = P(0, []);
    structs(p, 3);
    q = str(m) + "|" + str(n) + "|" + str(p.x);
    for (let t in p.tags) { q += t; }

    let list = [1];
    args(list, 0, 3);
    a += str(list[0]);

    num[][] rows = [[1]];
    grid(rows, 3);
    g += str(length(rows));
}
