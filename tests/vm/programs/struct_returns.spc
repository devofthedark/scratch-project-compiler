// The two `on` blocks use the same functions and take turns.
// expect: moved = 8 2, swapped = 2 1, nested = 1 2 3 4, sums = 5050 100, depth = 55 -10, ends = 3 4, first = 30 -30, second = 60 -60, picked = 2, chain = 111 2
struct Point { num x; num y; }
struct Line { Point from; Point to; }
str moved = "";
str swapped = "";
str nested = "";
str sums = "";
str depth = "";
str ends = "";
str first = "";
str second = "";
str chain = "";
num picked = 0;

fn text(Point p) -> str { return str(p.x) + " " + str(p.y); }
fn move(Point p, num dx) -> Point { return Point(p.x + dx, p.y); }
fn swap(Point p) -> Point { let x = p.x; return Point(p.y, x); }
fn point(num x, num y) -> Point { let p = Point(x, y); return p; }
fn line(num start) -> Line { return Line(point(start, start + 1), point(start + 2, start + 3)); }
fn end(num start) -> Point { let from = start; return line(from).to; }
fn sum(num last) -> Point {
    let result = Point(0, 0);
    for (let i = 1; i <= last; i++) { result = Point(result.x + i, i); }
    return result;
}
// Adds up on the way back, with a struct that has to survive the call.
fn down(num n) -> Point {
    if (n == 0) { return Point(0, 0); }
    let mine = Point(n, 0 - 1);
    let rest = down(n - 1);
    return Point(rest.x + mine.x, rest.y + mine.y);
}
fn slow(num n) -> Point {
    let result = Point(0, 0);
    for (let i = 0; i < 30; i++) { result = move(result, n); result.y -= n; }
    return result;
}
on started {
    moved = text(move(move(Point(1, 2), 3), 4));
    swapped = text(swap(Point(1, 2)));
    let l = line(1);
    nested = text(l.from) + " " + text(l.to);
    sums = text(sum(100));
    depth = text(down(10));
    ends = text(end(1));
    picked = swap(Point(1, 2)).x;
    let p = Point(1, 2);
    p = move(swap(swap(p)), swap(Point(10, 100)).x + swap(Point(10, 100)).y);
    chain = text(p);
}
on started { first = text(slow(1)); }
on started { second = text(slow(2)); }
