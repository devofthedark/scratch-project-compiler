struct Point { num x; num y; }
struct Line { Point from; Point to; }
on started { let l = Line(Point(1, 2), Point(3, 4)); let a = l * 2; }
