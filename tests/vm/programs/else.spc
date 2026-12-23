// expect: a = -1, b = 0, c = 1, d = 2, e = 5, f = 6, calls = 2
fn sign(num n) -> num {
    if (n > 0) { return 1; } else if (n < 0) { return -1; } else { return 0; }
}
// A call in the condition of an `else if` only runs when it is reached.
num calls = 0;
fn check(num n) -> bool { calls = calls + 1; return n == 2; }
on started {
    num a = sign(-5);
    num b = sign(0);
    num c = sign(9);
    num d = 0;
    if (a == 1) { d = 1; } else { d = 2; }
    num e = 0;
    if (true) { e = 5; } else if (check(2)) { e = 6; }
    num f = 0;
    if (check(1)) { f = 5; } else if (check(2)) { f = 6; } else if (check(3)) { f = 7; }
}
