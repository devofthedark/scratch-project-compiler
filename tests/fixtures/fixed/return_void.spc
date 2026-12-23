num g = 0;
fn f(num a) {
    if (a > 1) { return; }
    g = a;
}
on started {
    f(1);
}
