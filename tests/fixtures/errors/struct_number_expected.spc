struct Point { num x; num y; }
on started { let p = Point(1, 2); move_steps(1 - p); }