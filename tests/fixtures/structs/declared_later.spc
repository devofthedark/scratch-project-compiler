on started { let p = Point(1, 2); p.x = 3; show_at(p); }
fn show_at(Point p) { move_to(p.x, p.y); move_to(p.y, p.x); }
struct Point { num x; num y; }
