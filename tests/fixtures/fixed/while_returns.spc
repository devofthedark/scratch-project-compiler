fn next(num n) -> num { let more = n + 1; return more; }
on started {
    num a = 1;
    while (next(a) < 5) {
        a = 2;
        return;
    }
}
