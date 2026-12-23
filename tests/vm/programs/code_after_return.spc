// expect: a = 1
on started {
    num a = 1;
    if (a == 1) { return; a = 5; }
    a = 2;
}
