struct Point { num x; num y; } struct Pet { str name; num age = 1; Point at = Point(0, 0); }
on started { let p = Pet("a", 1, Point(1, 2), 4); }
