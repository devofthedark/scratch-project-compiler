struct Point { num x; num y; }
struct Size { num x; num y; }
on started { let p = Point(1, 2); if (p == Size(1, 2)) { } }
