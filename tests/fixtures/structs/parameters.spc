struct Point { num x; num y; }
struct Line { Point from; Point to; }
fn log(Point p) { say(p.x); say(p.y); }
// The editor needs different names for these.
fn log(num x, num y) { say(x); think(y); }
fn width(Line line) -> num { return line.to.x - line.from.x; }
fn draw(Line line, str color) { log(line.from); log(line.to); say(color); say(width(line)); }
on started {
    let line = Line(Point(1, 2), Point(3, 4));
    draw(line, "red");
    log(5, 6);
    draw(Line(line.to, Point(random(1, 9), width(line))), "blue");
}
