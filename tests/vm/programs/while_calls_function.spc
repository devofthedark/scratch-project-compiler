// expect: a = 8, calls = 9
num calls = 0;
fn next(num n) -> num { calls = calls + 1; return n + 1; }
on started {
    num a = 0;
    while (next(a) < 9) { a = a + 1; }
}
