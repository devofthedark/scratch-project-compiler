// `str` writes a struct like it is in a script.
// expect: flat = Point(1; -2.5), nested = Line(Point(3; 4); Point(5; 6)), mixed = Pet("Bo x"; true; 7), item = Point(8; 9), once = Point(1; 1), single = One(5), missing = Point(; ), joined = <One(5)>, same = true, recursive = Point(2; 0)Point(1; 0)Point(0; 0)
struct Point { num x; num y; }
struct Line { Point from; Point to; }
struct Pet { str name; bool tame; num age; }
struct One { num value; }
Point[] points = [Point(8, 9)];
str flat = ""; str nested = ""; str mixed = ""; str item = ""; str once = ""; str single = ""; str missing = "";
str joined = ""; str recursive = "";
bool same = false;
num calls = 0;
fn next() -> Point { calls++; let p = Point(calls, calls); return p; }
fn show(One o) -> str { return "<" + str(o) + ">"; }
// The expected values above are split at commas.
fn split(str text) -> str {
    let result = "";
    for (let i = 1; i <= length(text); i++) {
        if (letter_of(i, text) == ",") { result += ";"; } else { result += letter_of(i, text); }
    }
    return result;
}
fn down(Point p) -> str {
    if (p.x == 0) { return str(p); }
    let rest = down(Point(p.x - 1, 0));
    return str(p) + rest;
}
on started {
    flat = split(str(Point(1, -2.5)));
    nested = split(str(Line(Point(3, 4), Point(5, 6))));
    let pet = Pet("Bo x", 1 == 1, 7);
    mixed = split(str(pet));
    item = split(str(points[0]));
    // Works out the struct once.
    once = split(str(next()));
    single = str(One(5));
    missing = split(str(points[5]));
    joined = show(One(5));
    same = str(points[0]) == "Point(8, 9)";
    recursive = split(down(Point(2, 0)));
}
