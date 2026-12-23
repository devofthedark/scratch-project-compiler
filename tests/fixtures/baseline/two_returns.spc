fn pick(num a) -> num { if (a > 1) { return a; } return 0 - a; }
on started {
    num x = pick(1) * pick(2);
}
