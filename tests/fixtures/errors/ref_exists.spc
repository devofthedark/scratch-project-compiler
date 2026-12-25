struct Point { num x; num y; } Point[] all = []; Point p = Point(1, 2);
fn f(ref Point q) { } fn f(Point q) { }
