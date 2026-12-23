// expect: a = 9
fn ack(num m, num n) -> num {
    if (m == 0) { return n + 1; }
    if (n == 0) { return ack(m - 1, 1); }
    return ack(m - 1, ack(m, n - 1));
}
on started {
    num a = ack(2, 3);
}
