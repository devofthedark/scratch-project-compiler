fn fib(num n) -> num {
    if (n < 2) { return n; }
    return fib(n - 1) + fib(n - 2);
}
on started {
    num a = fib(10);
}
