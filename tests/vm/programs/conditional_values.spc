// `a ? b : c` only works out the side that it takes, also in conditions, constants, structs and arguments.
// expect: r = bigminuszeroplus, only = 21, calls = 2, points = P(2 | 1)4, loops = 3, others = 100|2|7, fast = 10
struct P { num x; num y; }
const DEBUG = true;
const SPEED = DEBUG ? 10 : 2;
let r = "";
let only = 0;
let calls = 0;
let points = "";
let loops = 0;
let others = "";
let fast = 0;
fn f(num x) -> num { calls++; return x; }
fn sign(num a) -> str { return a > 0 ? "plus" : a < 0 ? "minus" : "zero"; }
fn pick(bool b) -> P { return b ? P(1, 2) : P(3, 4); }
on started {
    let n = 5;
    r = (n > 3 ? "big" : "small") + sign(-1) + sign(0) + sign(4);
    only = (n > 3 ? f(1) : f(2)) + (n < 3 ? f(10) : f(20));
    let counted = calls;
    let p = n > 9 ? P(9, 9) : pick(true);
    p = n > 3 ? P(p.y, p.x) : p;
    points = "P(${p.x} | ${p.y})" + str((n > 9 ? p : pick(false)).y);
    while (loops < 10 ? f(loops) < 3 : false) { loops++; }
    let l = [1, 2];
    add(l, n > 3 ? 7 : 8);
    l[n > 3 ? 0 : 1] = n > 9 ? 1 : 100;
    others = join(l, "|");
    calls = counted;
    fast = SPEED;
}
