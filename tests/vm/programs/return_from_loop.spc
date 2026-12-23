// expect: a = 7, b = 0
fn first_factor(num n) -> num {
    num i = 2;
    while (i < n) {
        if (n % i == 0) { return i; }
        i = i + 1;
    }
    return 0;
}
on started {
    num a = first_factor(77);
    num b = first_factor(13);
}
