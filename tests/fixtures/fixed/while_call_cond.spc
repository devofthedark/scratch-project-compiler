fn add(num a, num b) -> num { let sum = a + b; return sum; }
on started {
    num a = 0;
    while (add(a, 1) < 10) { a = a + 1; }
}
