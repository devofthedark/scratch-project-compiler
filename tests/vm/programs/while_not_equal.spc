// expect: n = 0, steps = 7
on started {
    num n = 7;
    num steps = 0;
    while (n != 0) { n = n - 1; steps = steps + 1; }
}
