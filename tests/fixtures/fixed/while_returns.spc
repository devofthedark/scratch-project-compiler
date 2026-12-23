fn next(num n) -> num { return n + 1; }
on started {
    num a = 1;
    while (next(a) < 5) {
        a = 2;
        return;
    }
}
