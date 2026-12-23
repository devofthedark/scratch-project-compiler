// expect: a = 1234321, order = 4321
num order = 0;
fn walk(num n, num acc) -> num {
    num mine = acc * 10 + n;
    order = order * 10 + (5 - n);
    if (n == 4) { return mine; }
    num deeper = walk(n + 1, mine);
    return deeper * 10 + n;
}
on started {
    num a = walk(1, 0);
}
// `order` is global, so it must not be restored: 4, 3, 2, 1.
