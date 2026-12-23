// expect: a = 1, b = 1, c = 0, d = 1, e = 1
on started {
    num x = 1;
    num y = 2;
    num a = 0;
    num b = 0;
    num c = 0;
    num d = 0;
    num e = 0;
    if (!(x == 2) && y == 2) { a = 1; }
    if ((!(x == 2)) && y == 2 || x > 5) { b = 1; }
    if (!(x == 1 || y == 1)) { c = 1; }
    if (!!(x <= 1) && y >= 2) { d = 1; }
    if (x > 5 || !(y < 2) && x != 3) { e = 1; }
}
