struct Point { num x; num y; } Point[] all = []; Point p = Point(1, 2);
fn g() -> Point { return p; } fn f(ref num n) { } on started { f(g().x); }
