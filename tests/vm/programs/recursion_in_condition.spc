// expect: a = 1, b = 0, loops = 3
fn even(num n) -> num {
    if (n == 0) { return 1; }
    if (even(n - 1) == 1) { return 0; }
    return 1;
}
on started {
    num a = even(6);
    num b = even(7);
    num loops = 0;
    while (even(loops) == 1 || loops < 3) { loops = loops + 1; }
}
