fn add(num a, num b) -> num { return a + b; }
on started {
    num a = 0;
    while (add(a, 1) < 10) { a = a + 1; }
}
