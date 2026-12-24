// expect: follow = 2 0|1 9, one = 7, loops = 10 20, waits = 4, rounds = 5, flags_seen = yes no no, both = 3 4 3 4, scoped = 1 text, twice = 8 8, late = 2 1 2, clash = 5 6, big = 1 2 3 4 5 6, short = 0 1, inserted = 0 3|1 1|1 2, kept = 1
struct Point { num x; num y; }
struct One { num value; }
struct Flag { bool on_; str name; }
struct Text { str x; }
struct Triple { Point a; Point b; Point c; }
Point[] next = [Point(1, 9), Point(2, 0), Point(0, 5)];
Flag[] flags = [Flag(true, "a"), Flag(false, "b")];
One[] ones = [One(3), One(4)];
str follow = "";
str loops = "";
str flags_seen = "";
str both = "";
str scoped = "";
str twice = "";
str late = "";
str clash = "";
str big = "";
str short = "";
str inserted = "";
num one = 0;
num waits = 0;
num rounds = 0;
num calls = 0;
num kept = 0;

fn text(Point p) -> str { return str(p.x) + " " + str(p.y); }
fn count(num to) -> Point { calls++; let p = Point(to, calls); return p; }
fn add_ones(One a, One b) -> One { return One(a.value + b.value); }
fn double(Point p) -> Point { return Point(p.x + p.x, p.x + p.x); }
fn yes(Flag f) -> str { if (f.on_) { return "yes"; } return "no"; }
fn fast(num n) -> Point [no_refresh] {
    let p = Point(0, 0);
    while (p.x < n) { p = Point(p.x + 1, p.y + 2); }
    return p;
}
fn rotate(Triple t, num times) -> Triple {
    if (times == 0) { return t; }
    let next = Triple(t.b, t.c, t.a);
    return rotate(next, times - 1);
}
on started {
    // The index is part of what changes.
    let p = next[0];
    p = next[p.x];
    follow = text(p);
    p.x = 0;
    p = next[p.x];
    follow += "|" + text(p);

    one = add_ones(ones[0], ones[1]).value;
    let at = One(0);
    for (at.value = 0; at.value < 10; at.value++) { }
    loops = str(at.value) + " " + str(fast(10).y);
    // A condition works out its struct again for each round.
    while (count(0).y < 5) { rounds++; }
    rounds++;
    wait_until(count(3).x == 3);
    waits = calls - 2;

    flags_seen = yes(flags[0]) + " " + yes(flags[1]) + " " + yes(flags[7]);

    let a = Point(3, 4);
    let b = a;
    a = b;
    a = a;
    both = text(a) + " " + text(b);
    if (true) { let s = Point(1, 2); scoped = str(s.x); }
    if (true) { let s = Text("text"); scoped += " " + s.x; }
    // An argument that is used twice is only worked out once.
    twice = text(double(double(Point(2, 0))));
    let r = double(Point(random(1, 1000), 0));
    if (r.x != r.y) { twice = "different"; }

    let t = Triple(Point(1, 2), Point(3, 4), Point(5, 6));
    t = rotate(t, 1);
    t = Triple(t.c, t.a, t.b);
    big = text(t.a) + " " + text(t.b) + " " + text(t.c);

    calls = 0;
    if (false && count(1).x == 1) { calls = 100; }
    short = str(calls);
    if (true || count(1).x == 1) { short += " 1"; }

    clear(next);
    add(next, Point(1, 1));
    add(next, Point(length(next), 2));
    insert(next, length(next) - 2, Point(0, length(next) + 1));
    inserted = text(next[0]) + "|" + text(next[1]) + "|" + text(next[2]);

    calls = 1;
    let old = Point(calls, 0);
    late = str(count(9).y) + " " + str(old.x) + " " + str(calls);
}
// Its `x` would be called `own.x` in the editor, but the struct below has that name.
on received("own") { let x = 1; sleep(0.01); kept = x; }
on started {
    let x = 7;
    let own = Point(5, 6);
    clash = text(own);
    send_and_wait("own");
    if (own.x != 5 || x != 7) { clash = "overwritten"; }
}
