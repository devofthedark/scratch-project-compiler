// expect: a = 0, b = 5, c = 0, d = 0, e = 0
fn f(num set) -> num {
    if (set == 1) { num x = 5; }
    return x;
}
fn g(num n) -> num {
    if (n > 0) { num y = 5; num z = g(n - 1); return z; }
    return y;
}
num a = f(0);
num b = f(1);
num c = f(0);
num d = g(1);
if (a == 1) { num m = 5; }
num e = m;
