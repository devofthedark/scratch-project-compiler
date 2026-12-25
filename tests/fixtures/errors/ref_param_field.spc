struct Point { num x; num y; } Point[] all = []; Point p = Point(1, 2);
fn f(ref num n) { } fn g(Point q) { f(q.x); }
