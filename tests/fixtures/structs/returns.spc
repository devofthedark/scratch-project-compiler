struct Point { num x; num y; }
struct Line { Point from; Point to; }
fn moved(Point p, num dx) -> Point { return Point(p.x + dx, p.y); }
fn around(num angle) -> Point {
    let size = 10;
    return Point(cos(angle) * size, sin(angle) * size);
}
fn opposite(num angle) -> Point { say("turning"); return around(angle + 180); }
fn line(num angle) -> Line { return Line(around(angle), opposite(angle)); }
fn end(num angle) -> Point { let half = angle / 2; return line(half).to; }
on started {
    // Small enough to need no call.
    let p = moved(Point(1, 2), 3);
    p = moved(p, random(1, 5));
    // Read right where the function leaves it.
    p = around(30);
    p = end(30);
    say(around(60).y);
    // The second call comes before the first result is used.
    let both = Line(around(1), around(2));
    p = Point(around(3).y, around(3).x);
    around(4);
}
