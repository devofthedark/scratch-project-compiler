// `contains` and `index_of` also read variables after the calls of their statement, whatever they look for.
// expect: nums = no yes, texts = no yes, structs = no yes, points = no yes, inside = no yes, digit = no yes, places = 1 1 1 1, lists = no yes no yes, joined = no yes yes no, short = yes no, nested = yes, argument = yes, condition = yes, rounds = 3, returned = yes
struct Point { num x; num y; }
struct Name { str text; num id; }
num n = 1; str t = "a"; Point p = Point(1, 1); Name m = Name("a", 1);
num[] ns = [1, 2]; str[] ts = ["a", "b"]; Point[] ps = [Point(1, 1), Point(2, 2)]; Name[] ms = [Name("a", 1), Name("b", 2)];
num[] one = [1]; str[] some = ["a"]; Name[] few = [Name("a", 1)];
str nums = ""; str texts = ""; str structs = ""; str points = ""; str inside = ""; str digit = ""; str places = "";
str lists = ""; str joined = ""; str short = ""; str nested = ""; str argument = ""; str condition = "no"; str returned = "";
num rounds = 0;

fn change() -> bool { n = 2; t = "b2"; p = Point(2, 2); m = Name("b", 2); one[0] = 2; some[0] = "b"; few[0] = Name("b", 2); return true; }
fn reset() { n = 1; t = "a1"; p = Point(1, 1); m = Name("a", 1); one[0] = 1; some[0] = "a"; few[0] = Name("a", 1); }
fn first(bool a, bool b) -> str { if (a && b) { return "yes"; } return "no"; }
fn yes(bool a) -> str { if (a) { return "yes"; } return "no"; }
fn place(num a, bool b) -> num { return a; }
fn same(str a) -> str { return a; }
fn found() -> bool { return contains(some, "b") == change(); }
fn step() -> bool { rounds++; t = str(rounds) + "x"; return true; }
on started {
    reset(); nums = first(contains(one, 1), change());
    reset(); nums += " " + first(contains(one, 2), change());
    reset(); texts = first(contains(some, "a"), change());
    reset(); texts += " " + first(contains(some, "b"), change());
    reset(); structs = first(contains(few, Name("a", 1)), change());
    reset(); structs += " " + first(contains(few, Name("b", 2)), change());
    // Structs without texts have a custom block too.
    reset(); points = first(contains(ps, p) && index_of(ps, p) == 0, change());
    reset(); points += " " + first(index_of(ps, p) == 1, change());
    reset(); inside = first(contains(t, "a"), change());
    reset(); inside += " " + first(contains(t, "b"), change());
    // Scratch has a block for this one.
    reset(); digit = first(contains(t, "1"), change());
    reset(); digit += " " + first(contains(t, "2"), change());
    reset(); places = str(place(index_of(ns, n), change()));
    reset(); places += " " + str(place(index_of(ts, m.text), change()));
    reset(); places += " " + str(place(index_of(ps, p), change()));
    reset(); places += " " + str(place(index_of(ms, m), change()));
    reset(); lists = first(index_of(some, "a") == 0, change());
    reset(); lists += " " + first(index_of(some, "b") == 0, change());
    reset(); lists += " " + yes(!contains(few, m) == change());
    reset(); lists += " " + yes(contains(few, m) == change());
    reset(); joined = first(n == 1 && contains(some, "a"), change());
    reset(); joined += " " + first(n == 2 && contains(some, "b"), change());
    reset(); joined += " " + first(n == 3 || contains(t, "b"), change());
    reset(); joined += " " + first(n == 3 || contains(t, "a"), change());
    // These finish their left side first.
    reset(); short = yes(contains(some, "a") && change());
    reset(); short += " " + yes(contains(t, "b") && change());
    reset(); nested = first(contains(some, ts[index_of(ns, n)]) == contains(t, some[0]), change());
    // The argument of the first call is read when it runs.
    reset(); argument = yes(same(ts[index_of(ts, some[0])]) == "a" && change());
    reset(); if (contains(t, "b") == change()) { condition = "yes"; }
    reset(); returned = yes(found());
    while (contains(t, "3x") != step()) { }
}
