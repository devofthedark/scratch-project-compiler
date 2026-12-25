// A function can change its parameters, which are copies of what it gets.
// expect: r = 321, kept = 3, product = 120, point = 2 6 x!, original = 1 2, any = 4s, loops = 6, cat.total = 18, cat.mine = 2
struct P { num x; num y; }
let r = "";
let kept = 0;
let product = 0;
let point = "";
let original = "";
let any = "";
let loops = 0;
fn count(num n) -> str { let s = ""; while (n > 0) { s += str(n); n--; } return s; }
fn fact(num n) -> num { if (n < 2) { return 1; } let m = n; n -= 1; return m * fact(n) + n * 0; }
fn far(P p, str t) -> str { p.x += 5; t += "!"; p = P(p.y, p.x); return "${p.x} ${p.y} ${t}"; }
fn same<T>(T a, num n) -> T { n = 3; a = n > 2 ? a : a; return a; }
fn sum(num i) -> num { let s = 0; for (i = 0; i < 3; i++) { s += i; } return s + i; }
fn away(num secs, num to) -> num { to *= 2; secs += to; return secs; }
on started {
    kept = 3;
    r = count(kept);
    product = fact(5);
    let p = P(1, 2);
    point = far(p, "x");
    original = "${p.x} ${p.y}";
    any = str(same(4, 2)) + same("s", 2);
    loops = sum(9);
}
//// sprite cat
let total = 0;
let mine = 1;
on started { total = away(mine, 4) + away(mine, 4); mine += 1; }
