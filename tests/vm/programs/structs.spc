// A second start gives every field its first value again.
// actions: flag, wait, flag
// expect: swapped = 4 3, moved = 6 -8 Ann!, copy = 1 2 Ann true, total = 10, sum = 55, picked = 5
struct Point { num x; num y; }
struct Player { Point pos; str name; bool alive; }
struct Count { num left; num sum; }
str swapped = "";
str moved = "";
str copy = "";
num total = 0;
num sum = 0;
num picked = 0;
Player player = Player(Point(1, 2), "Ann", true);

fn text(Point p) -> str { return str(p.x) + " " + str(p.y); }
fn add_all(Point a, Point b) -> num {
    let c = Point(a.x + b.x, a.y + b.y);
    return c.x + c.y;
}
// The local struct has to survive the call.
fn count(Count c) -> num {
    if (c.left == 0) { return c.sum; }
    let next = Count(c.left - 1, c.sum + c.left);
    num result = count(next);
    if (next.left != c.left - 1) { return -1000; }
    return result;
}
on started {
    let p = Point(3, 4);
    p = Point(p.y, p.x);
    swapped = text(p);
    let other = player;
    player.pos = Point(p.x + 1, p.y - 7);
    player.pos.x++;
    player.pos.y *= 2;
    player.name += "!";
    player.alive = false;
    moved = text(player.pos) + " " + player.name;
    copy = text(other.pos) + " " + other.name + " " + str(other.alive);
    total = add_all(Point(1, 2), other.pos) + add_all(Point(0, 1), Point(1, 2));
    sum = count(Count(10, 0));
    picked = Point(count(Count(3, 0)), 5).y;
}
