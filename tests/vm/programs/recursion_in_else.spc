// Variables that are needed after a call in either half keep their values.
// expect: a = 12, b = 6
fn alternate(num n) -> num {
    num t = n;
    num below = 0;
    if (n == 0) { return 0; }
    if (n % 2 == 0) { below = alternate(n - 1); t = t + 1; } else { below = alternate(n - 1); }
    return below + t;
}
fn sum(num n) -> num {
    num t = n;
    if (n == 0) { t = 0; } else { num below = sum(n - 1); t = t + below; }
    return t;
}
on started {
    num a = alternate(4);
    num b = sum(3);
}
