num[] all = [1, 2]; let t = 0;
struct Point { num x; num y; }
Point[] path = [Point(1, 2)];
on started {
    for (let n in all) { t += n; }
    for (let p in path) { if (p.x == 1) { continue; } move_to(p.x, p.y); }
    for (str s in ["a", "b"]) { say(s); }
}
