// expect: basic = yes no no yes, text = no no no, nested = yes no, calls = 2, split = 0, missing = yes no, found = 2, rounds = 3, waited = 4 4, skipped = 0, deep = yes, flags = yes no, one = yes no, together = no yes no yes no yes yes
struct Point { num x; num y; }
struct Line { Point from; Point to; }
struct Name { str text; num id; }
struct Flag { bool up; num id; }
struct One { num value; }
Point[] points = [Point(0, 0), Point(1, 1), Point(2, 5)];
Name[] codes = [Name("07", 1), Name("7", 1)];
str basic = ""; str text = ""; str nested = ""; str missing = ""; str waited = ""; str deep = ""; str flags = "";
str one = ""; str together = "";
num calls = 0; num split = 0; num found = 0; num rounds = 0; num skipped = 0;
Point shared = Point(0, 0);
Name changing = Name("x", 1);

fn yes(bool b) -> str { if (b) { return "yes"; } return "no"; }
fn next() -> Point { calls++; let p = Point(calls, 0); return p; }
fn index(Point p) -> num {
    for (let i = 0; i < length(points); i++) { if (points[i] == p) { return i; } }
    return -1;
}
fn step(Point p) -> Point { let q = Point(p.x + 1, p.y + 1); return q; }
fn skip() -> Point { skipped++; return Point(0, 0); }
fn change() -> bool { changing = Name("y", 2); codes[0] = Name("y", 2); return true; }
fn start_again() { changing = Name("x", 1); codes[0] = Name("x", 1); }
fn first(bool b, bool c) -> str { if (b && c) { return "yes"; } return "no"; }
// The struct has to survive the call.
fn down(Point p, num n) -> bool {
    if (n == 0) { return true; }
    let mine = Point(p.x + n, p.y);
    let rest = down(mine, n - 1);
    return rest && mine == Point(p.x + n, p.y) && mine != p;
}
on started {
    let p = Point(1, 2);
    let q = p;
    basic = yes(p == q) + " " + yes(p != q);
    q.y = 3;
    basic += " " + yes(p == q) + " " + yes(p != q);
    text = yes(codes[0] == codes[1]) + " " + yes(Name("Bo", 1) == Name("bO", 1)) + " " + yes(Name("a", 1) == Name("a", 2));
    let l = Line(p, q);
    nested = yes(l == Line(Point(1, 2), Point(1, 3))) + " " + yes(l.from == l.to);
    // Both sides run, once each.
    if (next() == next()) { calls = 100; }
    // Both values come from the same item.
    for (let i = 0; i < 200; i++) { if (points[random(0, 1)] == Point(0, 1)) { split++; } }
    missing = yes(points[8] == points[9]) + " " + yes(points[9] == Point(0, 0));
    found = index(Point(2, 5));
    let at = Point(0, 0);
    while (step(at) != Point(4, 4)) { at = step(at); rounds++; }
    if (p == q && skip() == p) { skipped = 100; }
    deep = yes(down(p, 5));
    flags = yes(Flag(true, 1) == Flag(1 == 1, 1)) + " " + yes(Flag(true, 1) == Flag(false, 1));
    one = yes(One(3) == One(3)) + " " + yes(One(3) == One(4));
    // A call after the comparison changes the struct, which never was the first of these.
    start_again(); together = first(changing == Name("x", 2), change());
    start_again(); together += " " + first(changing == Name("x", 1), change());
    start_again(); together += " " + first(codes[0] == Name("x", 2), change());
    start_again(); together += " " + first(codes[0] == Name("x", 1), change());
    start_again(); together += " " + yes((changing == Name("x", 2)) == change());
    start_again(); together += " " + yes((changing != Name("x", 2)) == change());
    start_again(); together += " " + first(!(changing == Name("x", 2)), change());
    send("go");
    wait_until(shared == Point(4, 4));
    waited = str(shared.x) + " " + str(shared.y);
}
on received("go") { while (shared != Point(4, 4)) { shared = step(shared); sleep(0.001); } }
